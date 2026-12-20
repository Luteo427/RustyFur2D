# Записи 1362001–1363000

[По модулям](README.md) · [Предыдущий том](symbols-1362.md) · [Следующий том](symbols-1364.md)

<a id="sym-1362001"></a>

## AWorldDataLayers::PostEditUndo

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1462 · function

```
void AWorldDataLayers::PostEditUndo()
```

AST · строки 1462–1484

```
1464 Вызывает Super::PostEditUndo()
1466 Объявляет — bool bNeedResolve = CachedDataLayerInstances.Num() != GetDataLayerInstances().Num();
1467 Если (!bNeedResolve)
1469   Вызывает ForEachDataLayerInstance([this, &bNeedResolve](UDataLayerInstance* DataLayerInstance) { if (!CachedDataLayerInstances.Contains(DataLayerInstance)) { bNeedResolve = true; return false; } return true; })
1479 Если (bNeedResolve)
1481   Вызывает ResolveActorDescContainers()
1483 Вызывает CachedDataLayerInstances.Empty()
```

<a id="sym-1362002"></a>

## AWorldDataLayers::PostEditUndo::__anoneb1403211202

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1470 · function

```
AWorldDataLayers::PostEditUndo::__anoneb1403211202(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1470–1477

```
1469 Захват лямбды — [this, &bNeedResolve]
1471 Если (!CachedDataLayerInstances.Contains(DataLayerInstance))
1473   Записывает в bNeedResolve значение true
1474   Возвращает false
1476 Возвращает true
```

<a id="sym-1362003"></a>

## AWorldDataLayers::ShouldLevelKeepRefIfExternal

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1486 · function

```
bool AWorldDataLayers::ShouldLevelKeepRefIfExternal() const
```

AST · строки 1486–1489

```
1488 Возвращает !IsExternalDataLayerWorldDataLayers()
```

<a id="sym-1362004"></a>

## AWorldDataLayers::IsEditorOnly

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1491 · function

```
bool AWorldDataLayers::IsEditorOnly() const
```

Возвращает результат IsExternalDataLayerWorldDataLayers без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1491–1494

```
1493 Возвращает IsExternalDataLayerWorldDataLayers()
```

<a id="sym-1362005"></a>

## FWorldDataLayersEffectiveStates::FWorldDataLayersEffectiveStates

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1498 · function

```
FWorldDataLayersEffectiveStates::FWorldDataLayersEffectiveStates()
```

AST · строки 1498–1502

```
1499 Инициализирует — : UpdateEpoch(0) , AllEffectiveActiveDataLayerNamesEpoch(MAX_int32) , AllEffectiveLoadedDataLayerNamesEpoch(MAX_int32)
1502 Пустое тело функции.
```

<a id="sym-1362006"></a>

## FWorldDataLayersEffectiveStates::SetReplicatedEffectiveActiveDataLayerNames

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1504 · function

```
void FWorldDataLayersEffectiveStates::SetReplicatedEffectiveActiveDataLayerNames(const TArray<FName> & InRepEffectiveActiveDataLayerNames)
```

AST · строки 1504–1509

```
1506 Вызывает ReplicatedEffectiveActiveDataLayerNames.Reset()
1507 Вызывает ReplicatedEffectiveActiveDataLayerNames.Append(InRepEffectiveActiveDataLayerNames)
1508 Операция — ++UpdateEpoch
```

<a id="sym-1362007"></a>

## FWorldDataLayersEffectiveStates::SetReplicatedEffectiveLoadedDataLayerNames

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1511 · function

```
void FWorldDataLayersEffectiveStates::SetReplicatedEffectiveLoadedDataLayerNames(const TArray<FName> & InRepEffectiveLoadedDataLayerNames)
```

AST · строки 1511–1516

```
1513 Вызывает ReplicatedEffectiveLoadedDataLayerNames.Reset()
1514 Вызывает ReplicatedEffectiveLoadedDataLayerNames.Append(InRepEffectiveLoadedDataLayerNames)
1515 Операция — ++UpdateEpoch
```

<a id="sym-1362008"></a>

## FWorldDataLayersEffectiveStates::SetDataLayerEffectiveRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1518 · function

```
bool FWorldDataLayersEffectiveStates::SetDataLayerEffectiveRuntimeState(FName InDataLayerName,bool bIsLocalDataLayer,EDataLayerRuntimeState NewEffectiveRuntimeState,EDataLayerRuntimeState & OutOldEffectiveRuntimeState)
```

AST · строки 1518–1542

```
1520 Записывает в OutOldEffectiveRuntimeState значение GetDataLayerEffectiveRuntimeStateByName(InDataLayerName)
1521 Если (OutOldEffectiveRuntimeState != NewEffectiveRuntimeState)
1523   Объявляет — TSet<FName>& TargetEffectiveLoadedDataLayerNames = bIsLocalDataLayer ? LocalEffectiveLoadedDataLayerNames : ReplicatedEffectiveLoadedDataLayerNames;
1524   Объявляет — TSet<FName>& TargetEffectiveActiveDataLayerNames = bIsLocalDataLayer ? LocalEffectiveActiveDataLayerNames : ReplicatedEffectiveActiveDataLayerNames;
1526   Вызывает TargetEffectiveLoadedDataLayerNames.Remove(InDataLayerName)
1527   Вызывает TargetEffectiveActiveDataLayerNames.Remove(InDataLayerName)
1529   Если (NewEffectiveRuntimeState == EDataLayerRuntimeState::Loaded)
1531     Вызывает TargetEffectiveLoadedDataLayerNames.Add(InDataLayerName)
1533   Иначе
1533     Если (NewEffectiveRuntimeState == EDataLayerRuntimeState::Activated)
1535       Вызывает TargetEffectiveActiveDataLayerNames.Add(InDataLayerName)
1538   Операция — ++UpdateEpoch
1539   Возвращает true
1541 Возвращает false
```

<a id="sym-1362009"></a>

## FWorldDataLayersEffectiveStates::Reset

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1544 · function

```
void FWorldDataLayersEffectiveStates::Reset()
```

AST · строки 1544–1551

```
1546 Вызывает ReplicatedEffectiveActiveDataLayerNames.Reset()
1547 Вызывает ReplicatedEffectiveLoadedDataLayerNames.Reset()
1548 Вызывает LocalEffectiveActiveDataLayerNames.Reset()
1549 Вызывает LocalEffectiveLoadedDataLayerNames.Reset()
1550 Операция — ++UpdateEpoch
```

<a id="sym-1362010"></a>

## FWorldDataLayersEffectiveStates::GetDataLayerEffectiveRuntimeStateByName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1553 · function

```
EDataLayerRuntimeState FWorldDataLayersEffectiveStates::GetDataLayerEffectiveRuntimeStateByName(FName InDataLayerName) const
```

AST · строки 1553–1577

```
1555 Если (ReplicatedEffectiveActiveDataLayerNames.Contains(InDataLayerName))
1557   Вызывает check(!ReplicatedEffectiveLoadedDataLayerNames.Contains(InDataLayerName))
1558   Возвращает EDataLayerRuntimeState::Activated
1560 Иначе
1560   Если (ReplicatedEffectiveLoadedDataLayerNames.Contains(InDataLayerName))
1562     Вызывает check(!ReplicatedEffectiveActiveDataLayerNames.Contains(InDataLayerName))
1563     Возвращает EDataLayerRuntimeState::Loaded
1565   Иначе
1565     Если (LocalEffectiveActiveDataLayerNames.Contains(InDataLayerName))
1567       Вызывает check(!LocalEffectiveLoadedDataLayerNames.Contains(InDataLayerName))
1568       Возвращает EDataLayerRuntimeState::Activated
1570     Иначе
1570       Если (LocalEffectiveLoadedDataLayerNames.Contains(InDataLayerName))
1572         Вызывает check(!LocalEffectiveActiveDataLayerNames.Contains(InDataLayerName))
1573         Возвращает EDataLayerRuntimeState::Loaded
1576 Возвращает EDataLayerRuntimeState::Unloaded
```

<a id="sym-1362011"></a>

## FWorldDataLayersEffectiveStates::GetAllEffectiveActiveDataLayerNames

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1579 · function

```
const TSet<FName> & FWorldDataLayersEffectiveStates::GetAllEffectiveActiveDataLayerNames() const
```

Границы Ctags · строки 1579–1588

```
1581 Если (AllEffectiveActiveDataLayerNamesEpoch != UpdateEpoch)
1583   Записывает в AllEffectiveActiveDataLayerNames значение ReplicatedEffectiveActiveDataLayerNames
1584   Вызывает AllEffectiveActiveDataLayerNames.Append(LocalEffectiveActiveDataLayerNames)
1585   Записывает в AllEffectiveActiveDataLayerNamesEpoch значение UpdateEpoch
1587 Возвращает AllEffectiveActiveDataLayerNames
```

<a id="sym-1362012"></a>

## FWorldDataLayersEffectiveStates::GetAllEffectiveLoadedDataLayerNames

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayers.cpp, строка 1590 · function

```
const TSet<FName> & FWorldDataLayersEffectiveStates::GetAllEffectiveLoadedDataLayerNames() const
```

Границы Ctags · строки 1590–1599

```
1592 Если (AllEffectiveLoadedDataLayerNamesEpoch != UpdateEpoch)
1594   Записывает в AllEffectiveLoadedDataLayerNames значение ReplicatedEffectiveLoadedDataLayerNames
1595   Вызывает AllEffectiveLoadedDataLayerNames.Append(LocalEffectiveLoadedDataLayerNames)
1596   Записывает в AllEffectiveLoadedDataLayerNamesEpoch значение UpdateEpoch
1598 Возвращает AllEffectiveLoadedDataLayerNames
```

<a id="sym-1362013"></a>

## operator <<

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 22 · function

```
FArchive & operator <<(FArchive & Ar,FDataLayerInstanceDesc & Desc)
```

Границы Ctags · строки 22–74

```
24 Операция — Ar << Desc.Name << Desc.ParentName << Desc.bIsUsingAsset
26 Если (Ar.CustomVer(FFortniteSeasonBranchObjectVersion::GUID) < FFortniteSeasonBranchObjectVersion::FixedDataLayerInstanceDesc)
28   Операция — Ar << Desc.PrivateShortName
29   Если (Desc.bIsUsingAsset)
31     Операция — Ar << Desc.AssetPath << Desc.bDeprecatedIsRuntime
34 Иначе
36   Если (Desc.bIsUsingAsset)
38     Операция — Ar << Desc.AssetPath
40   Иначе
42     Операция — Ar << Desc.bDeprecatedIsRuntime << Desc.PrivateShortName
47 Если (Ar.IsLoading() && Desc.bIsUsingAsset)
49   Вызывает UAssetRegistryHelpers::FixupRedirectedAssetPath(Desc.AssetPath)
52 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::WorldPartitionActorFilter)
54   Операция — Ar << Desc.bIsIncludedInActorFilterDefault
57 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::WorldPartitionPrivateDataLayers)
59   Операция — Ar << Desc.bIsPrivate
61   Если (Desc.bIsPrivate)
63     Операция — Ar << Desc.PrivateShortName
64     Операция — Ar << Desc.bPrivateDataLayerSupportsActorFilter
68 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::WorldPartitionDataLayerDefaultRuntimeState)
70   Операция — Ar << Desc.InitialRuntimeState
73 Возвращает Ar
```

<a id="sym-1362014"></a>

## operator ==

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 76 · function

```
bool operator ==(const FDataLayerInstanceDesc & Lhs,const FDataLayerInstanceDesc & Rhs)
```

AST · строки 76–88

```
78 Возвращает (Lhs.Name == Rhs.Name) && (Lhs.ParentName == Rhs.ParentName) && (Lhs.bIsUsingAsset == Rhs.bIsUsingAsset) && (Lhs.AssetPath == Rhs.AssetPath) && (Lhs.bDeprecatedIsRuntime == Rhs.bDeprecatedIsRuntime) && (Lhs.PrivateShortName == Rhs.PrivateShortName) && (Lhs.bIsIncludedInActorFilterDefault == Rhs.bIsIncludedInActorFilterDefault) && (Lhs.bIsPrivate == Rhs.bIsPrivate) && (Lhs.bPrivateDataLayerSupportsActorFilter == Rhs.bPrivateDataLayerSupportsActorFilter) && (Lhs.InitialRuntimeState == Rhs.InitialRuntimeState)
```

<a id="sym-1362015"></a>

## operator <

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 90 · function

```
bool operator <(const FDataLayerInstanceDesc & Lhs,const FDataLayerInstanceDesc & Rhs)
```

AST · строки 90–129

```
92 Если (Lhs.Name == Rhs.Name)
94   Если (Lhs.ParentName == Rhs.ParentName)
96     Если (Lhs.bIsUsingAsset == Rhs.bIsUsingAsset)
98       Если (Lhs.AssetPath == Rhs.AssetPath)
100         Если (Lhs.bDeprecatedIsRuntime == Rhs.bDeprecatedIsRuntime)
102           Если (Lhs.PrivateShortName == Rhs.PrivateShortName)
104             Если (Lhs.bIsIncludedInActorFilterDefault == Rhs.bIsIncludedInActorFilterDefault)
106               Если (Lhs.bIsPrivate == Rhs.bIsPrivate)
108                 Если (Lhs.bPrivateDataLayerSupportsActorFilter == Rhs.bPrivateDataLayerSupportsActorFilter)
110                   Возвращает (int)Lhs.InitialRuntimeState < (int)Rhs.InitialRuntimeState
112                 Возвращает (int)Lhs.bPrivateDataLayerSupportsActorFilter < (int)Rhs.bPrivateDataLayerSupportsActorFilter
114               Возвращает (int)Lhs.bIsPrivate < (int)Rhs.bIsPrivate
116             Возвращает (int)Lhs.bIsIncludedInActorFilterDefault < (int)Rhs.bIsIncludedInActorFilterDefault
118           Возвращает Lhs.PrivateShortName < Rhs.PrivateShortName
120         Возвращает (int)Lhs.bDeprecatedIsRuntime < (int)Rhs.bDeprecatedIsRuntime
122       Возвращает Lhs.AssetPath.LexicalLess(Rhs.AssetPath)
124     Возвращает (int)Lhs.bIsUsingAsset < (int)Rhs.bIsUsingAsset
126   Возвращает Lhs.ParentName.LexicalLess(Rhs.ParentName)
128 Возвращает Lhs.Name.LexicalLess(Rhs.Name)
```

<a id="sym-1362016"></a>

## FDataLayerInstanceDesc::GetAsset

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 131 · function

```
UDataLayerAsset * FDataLayerInstanceDesc::GetAsset() const
```

AST · строки 131–139

```
133 Если (!bIsPrivate && IsUsingAsset() && !AssetPath.IsNone())
135   Объявляет — UDataLayerAsset* Asset = LoadObject<UDataLayerAsset>(nullptr, *AssetPath.ToString());
136   Возвращает Asset
138 Возвращает nullptr
```

<a id="sym-1362017"></a>

## FDataLayerInstanceDesc::GetDataLayerType

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 141 · function

```
EDataLayerType FDataLayerInstanceDesc::GetDataLayerType() const
```

AST · строки 141–157

```
143 Если (bIsPrivate)
145   Возвращает EDataLayerType::Editor
148 Если (IsUsingAsset())
150   Если (UDataLayerAsset* DataLayerAsset = GetAsset())
152     Возвращает DataLayerAsset->IsRuntime() ? EDataLayerType::Runtime : EDataLayerType::Editor
154   Возвращает EDataLayerType::Unknown
156 Возвращает bDeprecatedIsRuntime ? EDataLayerType::Runtime : EDataLayerType::Editor
```

<a id="sym-1362018"></a>

## FDataLayerInstanceDesc::GetShortName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 159 · function

```
FString FDataLayerInstanceDesc::GetShortName() const
```

AST · строки 159–168

```
161 Если (!bIsPrivate && IsUsingAsset())
163   Объявляет — static FString UnknownString("Unknown");
164   Объявляет — UDataLayerAsset* DataLayerAsset = GetAsset();
165   Возвращает DataLayerAsset ? DataLayerAsset->GetName() : UnknownString
167 Возвращает PrivateShortName
```

<a id="sym-1362019"></a>

## FDataLayerInstanceDesc::GetInitialRuntimeState

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 170 · function

```
EDataLayerRuntimeState FDataLayerInstanceDesc::GetInitialRuntimeState() const
```

AST · строки 170–173

```
172 Возвращает InitialRuntimeState
```

<a id="sym-1362020"></a>

## FDataLayerInstanceDesc::SupportsActorFilters

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 175 · function

```
bool FDataLayerInstanceDesc::SupportsActorFilters() const
```

AST · строки 175–191

```
177 Если (bIsPrivate)
179   Возвращает bPrivateDataLayerSupportsActorFilter
182 Если (IsUsingAsset())
184   Если (UDataLayerAsset* DataLayerAsset = GetAsset())
186     Возвращает DataLayerAsset->SupportsActorFilters()
190 Возвращает false
```

<a id="sym-1362021"></a>

## FDataLayerInstanceDesc::FDataLayerInstanceDesc

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 193 · function

```
FDataLayerInstanceDesc::FDataLayerInstanceDesc()
```

AST · строки 193–201

```
194 Инициализирует — : bIsUsingAsset(false) , bIsIncludedInActorFilterDefault(true) , bIsPrivate(false) , InitialRuntimeState(EDataLayerRuntimeState::Unloaded) , bPrivateDataLayerSupportsActorFilter(false) , bDeprecatedIsRuntime(false)
200 Пустое тело функции.
```

<a id="sym-1362022"></a>

## FDataLayerInstanceDesc::Init

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 203 · function

```
void FDataLayerInstanceDesc::Init(UDataLayerInstance * InDataLayerInstance)
```

AST · строки 203–221

```
205 Записывает в Name значение InDataLayerInstance->GetFName()
206 Записывает в ParentName значение InDataLayerInstance->GetParent() ? InDataLayerInstance->GetParent()->GetFName() : NAME_None
207 Объявляет — const UDataLayerInstanceWithAsset* DataLayerWithAsset = Cast<UDataLayerInstanceWithAsset>(InDataLayerInstance);
208 Объявляет — const UDataLayerAsset* DataLayerAsset = InDataLayerInstance->GetAsset();
209 Записывает в bIsUsingAsset значение InDataLayerInstance->Implements<UDataLayerInstanceWithAsset>() || (DataLayerAsset != nullptr)
210 Если (bIsUsingAsset && DataLayerAsset)
212   Записывает в AssetPath значение FName(DataLayerAsset->GetPathName())
213   Записывает в bIsPrivate значение DataLayerAsset->IsPrivate()
216 Записывает в bIsIncludedInActorFilterDefault значение InDataLayerInstance->IsIncludedInActorFilterDefault()
217 Записывает в bPrivateDataLayerSupportsActorFilter значение InDataLayerInstance->SupportsActorFilters()
218 Записывает в PrivateShortName значение InDataLayerInstance->GetDataLayerShortName()
219 Записывает в bDeprecatedIsRuntime значение InDataLayerInstance->IsRuntime()
220 Записывает в InitialRuntimeState значение InDataLayerInstance->GetInitialRuntimeState()
```

<a id="sym-1362023"></a>

## FWorldDataLayersActorDesc::FWorldDataLayersActorDesc

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 223 · function

```
FWorldDataLayersActorDesc::FWorldDataLayersActorDesc()
```

AST · строки 223–227

```
224 Инициализирует — : bIsValid(false) , bIsExternalDataLayerWorldDataLayers(false) , bUseExternalPackageDataLayerInstances(false)
227 Пустое тело функции.
```

<a id="sym-1362024"></a>

## FWorldDataLayersActorDesc::Init

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 229 · function

```
void FWorldDataLayersActorDesc::Init(const AActor * InActor)
```

AST · строки 229–244

```
231 Вызывает FWorldPartitionActorDesc::Init(InActor)
233 Объявляет — const AWorldDataLayers* WorldDataLayers = CastChecked<AWorldDataLayers>(InActor);
234 Записывает в bUseExternalPackageDataLayerInstances значение WorldDataLayers->IsUsingExternalPackageDataLayerInstances()
235 Записывает в bIsExternalDataLayerWorldDataLayers значение WorldDataLayers->IsExternalDataLayerWorldDataLayers()
236 Объявляет — const IDataLayerInstanceProvider* DataLayerInstanceProvider = CastChecked<IDataLayerInstanceProvider>(WorldDataLayers);
237 Перебор — for (UDataLayerInstance* DataLayerInstance : DataLayerInstanceProvider->GetDataLayerInstances())
239   Объявляет — FDataLayerInstanceDesc& DataLayerInstanceDesc = DataLayerInstances.Emplace_GetRef();
240   Вызывает DataLayerInstanceDesc.Init(DataLayerInstance)
243 Записывает в bIsValid значение true
```

<a id="sym-1362025"></a>

## FWorldDataLayersActorDesc::Equals

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 246 · function

```
bool FWorldDataLayersActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

AST · строки 246–256

```
248 Если (FWorldPartitionActorDesc::Equals(Other))
250   Объявляет — const FWorldDataLayersActorDesc* OtherDesc = (FWorldDataLayersActorDesc*)Other;
251   Возвращает (bUseExternalPackageDataLayerInstances == OtherDesc->bUseExternalPackageDataLayerInstances) && (bIsExternalDataLayerWorldDataLayers == OtherDesc->bIsExternalDataLayerWorldDataLayers) && CompareUnsortedArrays(DataLayerInstances, OtherDesc->DataLayerInstances)
255 Возвращает false
```

<a id="sym-1362026"></a>

## FWorldDataLayersActorDesc::Serialize

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 258 · function

```
void FWorldDataLayersActorDesc::Serialize(FArchive & Ar)
```

AST · строки 258–282

```
260 Вызывает Ar.UsingCustomVersion(FFortniteSeasonBranchObjectVersion::GUID)
261 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
262 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
264 Вызывает FWorldPartitionActorDesc::Serialize(Ar)
266 Если (!bIsDefaultActorDesc)
268   Если (Ar.CustomVer(FFortniteSeasonBranchObjectVersion::GUID) >= FFortniteSeasonBranchObjectVersion::AddedWorldDataLayersActorDesc)
270     Операция — Ar << DataLayerInstances
271     Записывает в bIsValid значение true
273   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::AddDataLayerInstanceExternalPackage)
275     Операция — Ar << bUseExternalPackageDataLayerInstances
277   Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) >= FUE5ReleaseStreamObjectVersion::WorldPartitionExternalDataLayers)
279     Операция — Ar << bIsExternalDataLayerWorldDataLayers
```

<a id="sym-1362027"></a>

## FWorldDataLayersActorDesc::IsRuntimeRelevant

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 284 · function

```
bool FWorldDataLayersActorDesc::IsRuntimeRelevant(const FWorldPartitionActorDescInstance * InActorDescInstance) const
```

AST · строки 284–293

```
286 Если (!FWorldPartitionActorDesc::IsRuntimeRelevant(InActorDescInstance))
288   Возвращает false
292 Возвращает !bIsExternalDataLayerWorldDataLayers
```

<a id="sym-1362028"></a>

## FWorldDataLayersActorDesc::GetExternalPackageDataLayerInstances

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 295 · function

```
const TArray<FDataLayerInstanceDesc> & FWorldDataLayersActorDesc::GetExternalPackageDataLayerInstances() const
```

Границы Ctags · строки 295–331

```
297 Вызывает check(bUseExternalPackageDataLayerInstances)
298 Если (!ExternalPackageDataLayerInstances.IsSet())
300   Объявляет — TArray<FDataLayerInstanceDesc> FoundDataLayerInstances;
301   Если (ULevel::GetIsLevelPartitionedFromPackage(ActorPath.GetLongPackageFName()))
303     Объявляет — FTopLevelAssetPath MapAssetName = ActorPath.GetAssetPath();
304     Объявляет — FString ExternalObjectsPath = FExternalPackageHelper::GetExternalObjectsPath(MapAssetName.GetPackageName().ToString());
307     Объявляет — IAssetRegistry & AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
308     Вызывает AssetRegistry.ScanSynchronous({ ExternalObjectsPath }, TArray<FString>())
310     Объявляет — FARFilter Filter;
311     Записывает в Filter.bRecursivePaths значение true
312     Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
313     Вызывает Filter.ClassPaths.Add(UDataLayerInstance::StaticClass()->GetClassPathName())
314     Записывает в Filter.bRecursiveClasses значение true
315     Вызывает Filter.PackagePaths.Add(*ExternalObjectsPath)
316     Объявляет — TArray<FAssetData> Assets;
317     Вызывает FExternalPackageHelper::GetSortedAssets(Filter, Assets)
319     Перебор — for (const FAssetData& Asset : Assets)
321       Объявляет — FDataLayerInstanceDesc DataLayerInstanceDesc;
322       Если (UDataLayerInstance::GetAssetRegistryInfoFromPackage(Asset, DataLayerInstanceDesc))
324         Вызывает FoundDataLayerInstances.Add(DataLayerInstanceDesc)
328   Записывает в ExternalPackageDataLayerInstances значение MoveTemp(FoundDataLayerInstances)
330 Возвращает ExternalPackageDataLayerInstances.GetValue()
```

<a id="sym-1362029"></a>

## FWorldDataLayersActorDesc::GetDataLayerInstances

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 333 · function

```
const TArray<FDataLayerInstanceDesc> & FWorldDataLayersActorDesc::GetDataLayerInstances() const
```

Границы Ctags · строки 333–336

```
335 Возвращает bUseExternalPackageDataLayerInstances ? GetExternalPackageDataLayerInstances() : DataLayerInstances
```

<a id="sym-1362030"></a>

## FWorldDataLayersActorDesc::ForEachDataLayerInstanceDesc

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 338 · function

```
void FWorldDataLayersActorDesc::ForEachDataLayerInstanceDesc(TFunctionRef<bool (const FDataLayerInstanceDesc &)> Func) const
```

AST · строки 338–347

```
340 Перебор — for (const FDataLayerInstanceDesc& DataLayerInstance : GetDataLayerInstances())
342   Если (!Func(DataLayerInstance))
344     Завершает вызов без значения
```

<a id="sym-1362031"></a>

## FWorldDataLayersActorDesc::GetDataLayerInstanceFromInstanceName

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 349 · function

```
const FDataLayerInstanceDesc * FWorldDataLayersActorDesc::GetDataLayerInstanceFromInstanceName(FName InDataLayerInstanceName) const
```

AST · строки 349–362

```
351 Объявляет — const FDataLayerInstanceDesc* FoundDataLayerInstanceDesc = nullptr;
352 Вызывает ForEachDataLayerInstanceDesc([InDataLayerInstanceName, &FoundDataLayerInstanceDesc](const FDataLayerInstanceDesc& DataLayerInstance) { if (DataLayerInstance.GetName().IsEqual(InDataLayerInstanceName, ENameCase::CaseSensitive)) { FoundDataLayerInstanceDesc = &DataLayerInstance; return false; } return true; })
361 Возвращает FoundDataLayerInstanceDesc
```

<a id="sym-1362032"></a>

## FWorldDataLayersActorDesc::GetDataLayerInstanceFromInstanceName::__anon4f168eb90102

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 353 · function

```
FWorldDataLayersActorDesc::GetDataLayerInstanceFromInstanceName::__anon4f168eb90102(const FDataLayerInstanceDesc& DataLayerInstance)
```

Лямбда AST · строки 353–360

```
352 Захват лямбды — [InDataLayerInstanceName, &FoundDataLayerInstanceDesc]
354 Если (DataLayerInstance.GetName().IsEqual(InDataLayerInstanceName, ENameCase::CaseSensitive))
356   Записывает в FoundDataLayerInstanceDesc значение &DataLayerInstance
357   Возвращает false
359 Возвращает true
```

<a id="sym-1362033"></a>

## FWorldDataLayersActorDesc::GetDataLayerInstanceFromAssetPath

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 364 · function

```
const FDataLayerInstanceDesc * FWorldDataLayersActorDesc::GetDataLayerInstanceFromAssetPath(FName InDataLayerAssetPath) const
```

AST · строки 364–377

```
366 Объявляет — const FDataLayerInstanceDesc* FoundDataLayerInstanceDesc = nullptr;
367 Вызывает ForEachDataLayerInstanceDesc([InDataLayerAssetPath, &FoundDataLayerInstanceDesc](const FDataLayerInstanceDesc& DataLayerInstance) { if (FName(DataLayerInstance.GetAssetPath()) == InDataLayerAssetPath) { FoundDataLayerInstanceDesc = &DataLayerInstance; return false; } return true; })
376 Возвращает FoundDataLayerInstanceDesc
```

<a id="sym-1362034"></a>

## FWorldDataLayersActorDesc::GetDataLayerInstanceFromAssetPath::__anon4f168eb90202

Source/Runtime/Engine/Private/WorldPartition/DataLayer/WorldDataLayersActorDesc.cpp, строка 368 · function

```
FWorldDataLayersActorDesc::GetDataLayerInstanceFromAssetPath::__anon4f168eb90202(const FDataLayerInstanceDesc& DataLayerInstance)
```

Лямбда AST · строки 368–375

```
367 Захват лямбды — [InDataLayerAssetPath, &FoundDataLayerInstanceDesc]
369 Если (FName(DataLayerInstance.GetAssetPath()) == InDataLayerAssetPath)
371   Записывает в FoundDataLayerInstanceDesc значение &DataLayerInstance
372   Возвращает false
374 Возвращает true
```

<a id="sym-1362035"></a>

## IStreamingGenerationErrorHandler::GetActorName

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.cpp, строка 7 · function

```
FString IStreamingGenerationErrorHandler::GetActorName(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

AST · строки 7–12

```
9 Объявляет — const FString ActorPath = ActorDescView.GetActorSoftPath().GetLongPackageName();
10 Объявляет — const FString ActorLabel = ActorDescView.GetActorLabelOrName().ToString();
11 Возвращает ActorPath + TEXT(".") + ActorLabel
```

<a id="sym-1362036"></a>

## IStreamingGenerationErrorHandler::GetFullActorName

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationErrorHandler.cpp, строка 14 · function

```
FString IStreamingGenerationErrorHandler::GetFullActorName(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

AST · строки 14–18

```
16 Объявляет — const FString ActorPackage = ActorDescView.GetActorPackage().ToString();
17 Возвращает GetActorName(ActorDescView) + TEXT(" (") + ActorPackage + TEXT(")")
```

<a id="sym-1362037"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidRuntimeGrid

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.cpp, строка 14 · function

```
void FStreamingGenerationLogErrorHandler::OnInvalidRuntimeGrid(const IWorldPartitionActorDescInstanceView & ActorDescView,FName GridName)
```

AST · строки 14–17

```
16 Вызывает UE_ASSET_LOG_ACTORDESCVIEW(LogWorldPartition, Log, ActorDescView, TEXT("Actor %s has an invalid runtime grid %s"), *GetActorName(ActorDescView), *GridName.ToString())
```

<a id="sym-1362038"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidReference

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.cpp, строка 19 · function

```
void FStreamingGenerationLogErrorHandler::OnInvalidReference(const IWorldPartitionActorDescInstanceView & ActorDescView,const FGuid & ReferenceGuid,IWorldPartitionActorDescInstanceView * ReferenceActorDescView)
```

AST · строки 19–22

```
21 Вызывает UE_ASSET_LOG_ACTORDESCVIEW(LogWorldPartition, Log, ActorDescView, TEXT("Actor %s has an invalid reference to %s"), *GetActorName(ActorDescView), ReferenceActorDescView ? *GetActorName(*ReferenceActorDescView) : *ReferenceGuid.ToString())
```

<a id="sym-1362039"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidReferenceGridPlacement

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.cpp, строка 24 · function

```
void FStreamingGenerationLogErrorHandler::OnInvalidReferenceGridPlacement(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

AST · строки 24–30

```
26 Объявляет — static const FString SpatiallyLoadedActor("Spatially loaded actor");
27 Объявляет — static const FString NonSpatiallyLoadedActor("Non-spatially loaded actor");
29 Вызывает UE_ASSET_LOG_ACTORDESCVIEW(LogWorldPartition, Log, ActorDescView, TEXT("%s %s reference %s %s"), ActorDescView.GetIsSpatiallyLoaded() ? *SpatiallyLoadedActor : *NonSpatiallyLoadedActor, *GetActorName(ActorDescView), ReferenceActorDescView.GetIsSpatiallyLoaded() ? *SpatiallyLoadedActor : *NonSpatiallyLoadedActor, *GetActorName(ReferenceActorDescView))
```

<a id="sym-1362040"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidReferenceDataLayers

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.cpp, строка 32 · function

```
void FStreamingGenerationLogErrorHandler::OnInvalidReferenceDataLayers(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView,EDataLayerInvalidReason Reason)
```

AST · строки 32–46

```
34 Объявляет — const FString ActorName = GetActorName(ActorDescView);
35 Объявляет — const FString ReferenceActorName = GetActorName(ReferenceActorDescView);
37 Выбор ветви — switch (Reason)
39   Ветка EDataLayerInvalidReason::ReferencedActorDifferentRuntimeDataLayers
40     Вызывает UE_ASSET_LOG_ACTORDESCVIEW(LogWorldPartition, Log, ActorDescView, TEXT("Actor %s references an actor %s in a different set of runtime data layers"), *ActorName, *ReferenceActorName)
41     Выходит из ближайшего цикла или switch — break;
42   Ветка EDataLayerInvalidReason::ReferencedActorDifferentExternalDataLayer
43     Вызывает UE_ASSET_LOG_ACTORDESCVIEW(LogWorldPartition, Log, ActorDescView, TEXT("Actor %s references an actor %s with a different external data layer"), *ActorName, *ReferenceActorName)
44     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1362041"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidReferenceRuntimeGrid

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.cpp, строка 48 · function

```
void FStreamingGenerationLogErrorHandler::OnInvalidReferenceRuntimeGrid(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

AST · строки 48–51

```
50 Вызывает UE_ASSET_LOG_ACTORDESCVIEW(LogWorldPartition, Log, ActorDescView, TEXT("Actor %s references an actor in a different runtime grid %s"), *GetActorName(ActorDescView), *GetActorName(ReferenceActorDescView))
```

<a id="sym-1362042"></a>

## FStreamingGenerationLogErrorHandler::OnDataLayersLoadFilterMismatch

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.cpp, строка 53 · function

```
void FStreamingGenerationLogErrorHandler::OnDataLayersLoadFilterMismatch(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

AST · строки 53–56

```
55 Вызывает UE_ASSET_LOG_ACTORDESCVIEW(LogWorldPartition, Log, ActorDescView, TEXT("Actor %s contains runtime data layers with different types of Load Filter"), *GetActorName(ActorDescView))
```

<a id="sym-1362043"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidWorldReference

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.cpp, строка 58 · function

```
void FStreamingGenerationLogErrorHandler::OnInvalidWorldReference(const IWorldPartitionActorDescInstanceView & ActorDescView,EWorldReferenceInvalidReason Reason)
```

AST · строки 58–69

```
60 Выбор ветви — switch(Reason)
62   Ветка EWorldReferenceInvalidReason::ReferencedActorIsSpatiallyLoaded
63     Вызывает UE_ASSET_LOG_ACTORDESCVIEW(LogWorldPartition, Log, ActorDescView, TEXT("World references spatially loaded actor %s"), *GetActorName(ActorDescView))
64     Выходит из ближайшего цикла или switch — break;
65   Ветка EWorldReferenceInvalidReason::ReferencedActorHasDataLayers
66     Вызывает UE_ASSET_LOG_ACTORDESCVIEW(LogWorldPartition, Log, ActorDescView, TEXT("World references actor %s with data layers"), *GetActorName(ActorDescView))
67     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1362044"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidReferenceDataLayerAsset

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.cpp, строка 71 · function

```
void FStreamingGenerationLogErrorHandler::OnInvalidReferenceDataLayerAsset(const UDataLayerInstanceWithAsset * DataLayerInstance)
```

AST · строки 71–74

```
73 Вызывает UE_ASSET_LOG(LogWorldPartition, Log, DataLayerInstance, TEXT("Data Layer does not have a Data Layer asset"))
```

<a id="sym-1362045"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidDataLayerAssetType

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.cpp, строка 76 · function

```
void FStreamingGenerationLogErrorHandler::OnInvalidDataLayerAssetType(const UDataLayerInstanceWithAsset * DataLayerInstance,const UDataLayerAsset * DataLayerAsset)
```

AST · строки 76–79

```
78 Вызывает UE_ASSET_LOG(LogWorldPartition, Log, DataLayerInstance, TEXT("Data Layer is not compatible with Data Layer asset %s type %s"), *DataLayerAsset->GetName(), *DataLayerAsset->GetClass()->GetName())
```

<a id="sym-1362046"></a>

## FStreamingGenerationLogErrorHandler::OnDataLayerHierarchyTypeMismatch

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.cpp, строка 81 · function

```
void FStreamingGenerationLogErrorHandler::OnDataLayerHierarchyTypeMismatch(const UDataLayerInstance * DataLayerInstance,const UDataLayerInstance * Parent,EDataLayerHierarchyInvalidReason Reason)
```

AST · строки 81–95

```
83 Выбор ветви — switch (Reason)
85   Ветка EDataLayerHierarchyInvalidReason::ClientOnlyDataLayerCantBeChild
86     Вызывает UE_ASSET_LOG(LogWorldPartition, Log, DataLayerInstance, TEXT("Client-only Data Layer %s can't be child of parent %s"), *DataLayerInstance->GetDataLayerFullName(), *Parent->GetDataLayerFullName())
87     Выходит из ближайшего цикла или switch — break;
88   Ветка EDataLayerHierarchyInvalidReason::ServerOnlyDataLayerCantBeChild
89     Вызывает UE_ASSET_LOG(LogWorldPartition, Log, DataLayerInstance, TEXT("Server-only Data Layer %s can't be child of parent %s"), *DataLayerInstance->GetDataLayerFullName(), *Parent->GetDataLayerFullName())
90     Выходит из ближайшего цикла или switch — break;
91   Ветка EDataLayerHierarchyInvalidReason::IncompatibleDataLayerType
92     Вызывает UE_ASSET_LOG(LogWorldPartition, Log, DataLayerInstance, TEXT("Data Layer %s is of Type %s and its parent %s is of type %s"), *DataLayerInstance->GetDataLayerFullName(), *UEnum::GetValueAsString(DataLayerInstance->GetType()), *Parent->GetDataLayerFullName(), *UEnum::GetValueAsString(Parent->GetType()))
93     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1362047"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidWorldDataLayersReference

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.cpp, строка 97 · function

```
void FStreamingGenerationLogErrorHandler::OnInvalidWorldDataLayersReference(const AWorldDataLayers * WorldDataLayers,const UDataLayerInstance * DataLayerInstance,const FText & Reason)
```

AST · строки 97–100

```
99 Вызывает UE_ASSET_LOG(LogWorldPartition, Log, DataLayerInstance, TEXT("Actor %s can't reference data layer %s because of asset reference restrictions (%s)"), *WorldDataLayers->GetName(), *DataLayerInstance->GetDataLayerFullName(), *Reason.ToString())
```

<a id="sym-1362048"></a>

## FStreamingGenerationLogErrorHandler::OnDataLayerAssetConflict

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.cpp, строка 102 · function

```
void FStreamingGenerationLogErrorHandler::OnDataLayerAssetConflict(const UDataLayerInstanceWithAsset * DataLayerInstance,const UDataLayerInstanceWithAsset * ConflictingDataLayerInstance)
```

AST · строки 102–105

```
104 Вызывает UE_ASSET_LOG(LogWorldPartition, Log, DataLayerInstance, TEXT("Data Layer Instance %s and Data Layer Instance %s are both referencing Data Layer Asset %s"), *DataLayerInstance->GetFName().ToString(), *ConflictingDataLayerInstance->GetFName().ToString(), *DataLayerInstance->GetAsset()->GetFullName())
```

<a id="sym-1362049"></a>

## FStreamingGenerationLogErrorHandler::OnActorNeedsResave

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.cpp, строка 107 · function

```
void FStreamingGenerationLogErrorHandler::OnActorNeedsResave(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

AST · строки 107–110

```
109 Вызывает UE_ASSET_LOG_ACTORDESCVIEW(LogWorldPartition, Log, ActorDescView, TEXT("Actor %s needs to be resaved"), *GetActorName(ActorDescView))
```

<a id="sym-1362050"></a>

## FStreamingGenerationLogErrorHandler::OnLevelInstanceInvalidWorldAsset

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.cpp, строка 112 · function

```
void FStreamingGenerationLogErrorHandler::OnLevelInstanceInvalidWorldAsset(const IWorldPartitionActorDescInstanceView & ActorDescView,FName WorldAsset,ELevelInstanceInvalidReason Reason)
```

AST · строки 112–134

```
114 Объявляет — const FString ActorName = GetActorName(ActorDescView);
116 Выбор ветви — switch (Reason)
118   Ветка ELevelInstanceInvalidReason::WorldAssetNotFound
119     Вызывает UE_ASSET_LOG_ACTORDESCVIEW(LogWorldPartition, Log, ActorDescView, TEXT("Actor %s has an invalid world asset %s"), *ActorName, *WorldAsset.ToString())
120     Выходит из ближайшего цикла или switch — break;
121   Ветка ELevelInstanceInvalidReason::WorldAssetDontContainActorsMetadata
122     Вызывает UE_ASSET_LOG_ACTORDESCVIEW(LogWorldPartition, Log, ActorDescView, TEXT("Actor %s world asset %s is not using external actors, resave level to add compatibility."), *ActorName, *WorldAsset.ToString())
123     Выходит из ближайшего цикла или switch — break;
124   Ветка ELevelInstanceInvalidReason::WorldAssetIncompatiblePartitioned
125     Вызывает UE_ASSET_LOG_ACTORDESCVIEW(LogWorldPartition, Log, ActorDescView, TEXT("Actor %s world asset %s is partitioned but not marked as compatible"), *ActorName, *WorldAsset.ToString())
126     Выходит из ближайшего цикла или switch — break;
127   Ветка ELevelInstanceInvalidReason::WorldAssetHasInvalidContainer
128     Вызывает UE_ASSET_LOG_ACTORDESCVIEW(LogWorldPartition, Log, ActorDescView, TEXT("Actor %s world asset %s has an invalid container"), *ActorName, *WorldAsset.ToString())
129     Выходит из ближайшего цикла или switch — break;
130   Ветка ELevelInstanceInvalidReason::CirculalReference
131     Вызывает UE_ASSET_LOG_ACTORDESCVIEW(LogWorldPartition, Log, ActorDescView, TEXT("Actor %s world asset %s has a circular reference"), *ActorName, *WorldAsset.ToString())
132     Выходит из ближайшего цикла или switch — break;
133 Операция — ;
```

<a id="sym-1362051"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidActorFilterReference

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.cpp, строка 136 · function

```
void FStreamingGenerationLogErrorHandler::OnInvalidActorFilterReference(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

AST · строки 136–139

```
138 Вызывает UE_ASSET_LOG_ACTORDESCVIEW(LogWorldPartition, Log, ReferenceActorDescView, TEXT("Actor %s will not be filtered out because it is referenced by Actor %s not part of the filter"), *GetActorName(ReferenceActorDescView), *GetActorName(ActorDescView))
```

<a id="sym-1362052"></a>

## FStreamingGenerationLogErrorHandler::OnInvalidHLODLayer

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.cpp, строка 141 · function

```
void FStreamingGenerationLogErrorHandler::OnInvalidHLODLayer(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

AST · строки 141–144

```
143 Вызывает UE_ASSET_LOG_ACTORDESCVIEW(LogWorldPartition, Log, ActorDescView, TEXT("Actor %s has an invalid HLOD layer %s"), *GetActorName(ActorDescView), *ActorDescView.GetHLODLayer().ToString())
```

<a id="sym-1362053"></a>

## FStreamingGenerationLogErrorHandler::OnUnsupportedHLODLayer

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.cpp, строка 146 · function

```
void FStreamingGenerationLogErrorHandler::OnUnsupportedHLODLayer(const IWorldPartitionActorDescInstanceView & ActorDescView,const UHLODLayer * HLODLayer,EHLODLayerUnsupportedReason Reason)
```

AST · строки 146–157

```
148 Объявляет — FString LayerType = HLODLayer ? StaticEnum<EHLODLayerType>()->GetDisplayNameTextByValue((int64)HLODLayer->GetLayerType()).ToString() : TEXT("Unknown");
150 Выбор ветви — switch (Reason)
152   Ветка EHLODLayerUnsupportedReason::ActorClassUnsupportedByLayerType
153     Вызывает UE_ASSET_LOG_ACTORDESCVIEW(LogWorldPartition, Log, ActorDescView, TEXT("Actor %s of class '%s' is unsupported by HLOD Layer %s of type '%s'"), *GetActorName(ActorDescView), *ActorDescView.GetActorNativeClass()->GetName(), *ActorDescView.GetHLODLayer().ToString(), *LayerType)
155     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1362054"></a>

## FStreamingGenerationLogErrorHandler::OnRejectedActorDescViewMutator

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationLogErrorHandler.cpp, строка 159 · function

```
void FStreamingGenerationLogErrorHandler::OnRejectedActorDescViewMutator(const IWorldPartitionActorDescInstanceView & ActorDescView,const FActorDescViewMutator & RejectedOverrides,EActorDescViewMutatorRejectedReason Reason)
```

AST · строки 159–172

```
161 Выбор ветви — switch (Reason)
163   Ветка EActorDescViewMutatorRejectedReason::DivergesClusterRuntimeGrid
164     Вызывает UE_ASSET_LOG_ACTORDESCVIEW(LogWorldPartition, Log, ActorDescView, TEXT("Mutator override rejected: cannot set actor %s RuntimeGrid to %s because it would split a reference-connected cluster"), *GetActorName(ActorDescView), *RejectedOverrides.RuntimeGrid.GetValue().ToString())
166     Выходит из ближайшего цикла или switch — break;
167   Ветка EActorDescViewMutatorRejectedReason::DivergesClusterIsSpatiallyLoaded
168     Вызывает UE_ASSET_LOG_ACTORDESCVIEW(LogWorldPartition, Log, ActorDescView, TEXT("Mutator override rejected: cannot set actor %s IsSpatiallyLoaded to %s because it would split a reference-connected cluster"), *GetActorName(ActorDescView), RejectedOverrides.bIsSpatiallyLoaded.GetValue() ? TEXT("true") : TEXT("false"))
170     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1362055"></a>

## FStreamingGenerationMapCheckErrorHandler::HandleTokenizedMessage

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationMapCheckErrorHandler.cpp, строка 7 · function

```
void FStreamingGenerationMapCheckErrorHandler::HandleTokenizedMessage(TSharedRef<FTokenizedMessage> && ErrorMessage)
```

AST · строки 7–10

```
9 Вызывает FMessageLog("MapCheck").AddMessage(ErrorMessage)
```

<a id="sym-1362056"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidRuntimeGrid

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.cpp, строка 6 · function

```
void FStreamingGenerationProxyErrorHandler::OnInvalidRuntimeGrid(const IWorldPartitionActorDescInstanceView & ActorDescView,FName GridName)
```

Передаёт управление InnerErrorHandler->OnInvalidRuntimeGrid с аргументами ActorDescView, GridName. Сам вызов записан как отдельная инструкция.

AST · строки 6–9

```
8 Вызывает InnerErrorHandler->OnInvalidRuntimeGrid(ActorDescView, GridName)
```

<a id="sym-1362057"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidReference

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.cpp, строка 11 · function

```
void FStreamingGenerationProxyErrorHandler::OnInvalidReference(const IWorldPartitionActorDescInstanceView & ActorDescView,const FGuid & ReferenceGuid,IWorldPartitionActorDescInstanceView * ReferenceActorDescView)
```

Передаёт управление InnerErrorHandler->OnInvalidReference с аргументами ActorDescView, ReferenceGuid, ReferenceActorDescView. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает InnerErrorHandler->OnInvalidReference(ActorDescView, ReferenceGuid, ReferenceActorDescView)
```

<a id="sym-1362058"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidReferenceGridPlacement

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.cpp, строка 16 · function

```
void FStreamingGenerationProxyErrorHandler::OnInvalidReferenceGridPlacement(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

Передаёт управление InnerErrorHandler->OnInvalidReferenceGridPlacement с аргументами ActorDescView, ReferenceActorDescView. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает InnerErrorHandler->OnInvalidReferenceGridPlacement(ActorDescView, ReferenceActorDescView)
```

<a id="sym-1362059"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidReferenceDataLayers

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.cpp, строка 21 · function

```
void FStreamingGenerationProxyErrorHandler::OnInvalidReferenceDataLayers(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView,EDataLayerInvalidReason Reason)
```

Передаёт управление InnerErrorHandler->OnInvalidReferenceDataLayers с аргументами ActorDescView, ReferenceActorDescView, Reason. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает InnerErrorHandler->OnInvalidReferenceDataLayers(ActorDescView, ReferenceActorDescView, Reason)
```

<a id="sym-1362060"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidReferenceRuntimeGrid

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.cpp, строка 26 · function

```
void FStreamingGenerationProxyErrorHandler::OnInvalidReferenceRuntimeGrid(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

Передаёт управление InnerErrorHandler->OnInvalidReferenceRuntimeGrid с аргументами ActorDescView, ReferenceActorDescView. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает InnerErrorHandler->OnInvalidReferenceRuntimeGrid(ActorDescView, ReferenceActorDescView)
```

<a id="sym-1362061"></a>

## FStreamingGenerationProxyErrorHandler::OnDataLayersLoadFilterMismatch

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.cpp, строка 31 · function

```
void FStreamingGenerationProxyErrorHandler::OnDataLayersLoadFilterMismatch(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

Передаёт управление InnerErrorHandler->OnDataLayersLoadFilterMismatch с аргументами ActorDescView. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает InnerErrorHandler->OnDataLayersLoadFilterMismatch(ActorDescView)
```

<a id="sym-1362062"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidWorldReference

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.cpp, строка 36 · function

```
void FStreamingGenerationProxyErrorHandler::OnInvalidWorldReference(const IWorldPartitionActorDescInstanceView & ActorDescView,EWorldReferenceInvalidReason Reason)
```

Передаёт управление InnerErrorHandler->OnInvalidWorldReference с аргументами ActorDescView, Reason. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает InnerErrorHandler->OnInvalidWorldReference(ActorDescView, Reason)
```

<a id="sym-1362063"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidReferenceDataLayerAsset

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.cpp, строка 41 · function

```
void FStreamingGenerationProxyErrorHandler::OnInvalidReferenceDataLayerAsset(const UDataLayerInstanceWithAsset * DataLayerInstance)
```

Передаёт управление InnerErrorHandler->OnInvalidReferenceDataLayerAsset с аргументами DataLayerInstance. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает InnerErrorHandler->OnInvalidReferenceDataLayerAsset(DataLayerInstance)
```

<a id="sym-1362064"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidDataLayerAssetType

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.cpp, строка 46 · function

```
void FStreamingGenerationProxyErrorHandler::OnInvalidDataLayerAssetType(const UDataLayerInstanceWithAsset * DataLayerInstance,const UDataLayerAsset * DataLayerAsset)
```

Передаёт управление InnerErrorHandler->OnInvalidDataLayerAssetType с аргументами DataLayerInstance, DataLayerAsset. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает InnerErrorHandler->OnInvalidDataLayerAssetType(DataLayerInstance, DataLayerAsset)
```

<a id="sym-1362065"></a>

## FStreamingGenerationProxyErrorHandler::OnDataLayerHierarchyTypeMismatch

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.cpp, строка 51 · function

```
void FStreamingGenerationProxyErrorHandler::OnDataLayerHierarchyTypeMismatch(const UDataLayerInstance * DataLayerInstance,const UDataLayerInstance * Parent,EDataLayerHierarchyInvalidReason Reason)
```

Передаёт управление InnerErrorHandler->OnDataLayerHierarchyTypeMismatch с аргументами DataLayerInstance, Parent, Reason. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает InnerErrorHandler->OnDataLayerHierarchyTypeMismatch(DataLayerInstance, Parent, Reason)
```

<a id="sym-1362066"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidWorldDataLayersReference

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.cpp, строка 56 · function

```
void FStreamingGenerationProxyErrorHandler::OnInvalidWorldDataLayersReference(const AWorldDataLayers * WorldDataLayers,const UDataLayerInstance * DataLayerInstance,const FText & Reason)
```

Передаёт управление InnerErrorHandler->OnInvalidWorldDataLayersReference с аргументами WorldDataLayers, DataLayerInstance, Reason. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает InnerErrorHandler->OnInvalidWorldDataLayersReference(WorldDataLayers, DataLayerInstance, Reason)
```

<a id="sym-1362067"></a>

## FStreamingGenerationProxyErrorHandler::OnDataLayerAssetConflict

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.cpp, строка 61 · function

```
void FStreamingGenerationProxyErrorHandler::OnDataLayerAssetConflict(const UDataLayerInstanceWithAsset * DataLayerInstance,const UDataLayerInstanceWithAsset * ConflictingDataLayerInstance)
```

Передаёт управление InnerErrorHandler->OnDataLayerAssetConflict с аргументами DataLayerInstance, ConflictingDataLayerInstance. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает InnerErrorHandler->OnDataLayerAssetConflict(DataLayerInstance, ConflictingDataLayerInstance)
```

<a id="sym-1362068"></a>

## FStreamingGenerationProxyErrorHandler::OnActorNeedsResave

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.cpp, строка 66 · function

```
void FStreamingGenerationProxyErrorHandler::OnActorNeedsResave(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

Передаёт управление InnerErrorHandler->OnActorNeedsResave с аргументами ActorDescView. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает InnerErrorHandler->OnActorNeedsResave(ActorDescView)
```

<a id="sym-1362069"></a>

## FStreamingGenerationProxyErrorHandler::OnLevelInstanceInvalidWorldAsset

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.cpp, строка 71 · function

```
void FStreamingGenerationProxyErrorHandler::OnLevelInstanceInvalidWorldAsset(const IWorldPartitionActorDescInstanceView & ActorDescView,FName WorldAsset,ELevelInstanceInvalidReason Reason)
```

Передаёт управление InnerErrorHandler->OnLevelInstanceInvalidWorldAsset с аргументами ActorDescView, WorldAsset, Reason. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает InnerErrorHandler->OnLevelInstanceInvalidWorldAsset(ActorDescView, WorldAsset, Reason)
```

<a id="sym-1362070"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidActorFilterReference

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.cpp, строка 76 · function

```
void FStreamingGenerationProxyErrorHandler::OnInvalidActorFilterReference(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

Передаёт управление InnerErrorHandler->OnInvalidActorFilterReference с аргументами ActorDescView, ReferenceActorDescView. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает InnerErrorHandler->OnInvalidActorFilterReference(ActorDescView, ReferenceActorDescView)
```

<a id="sym-1362071"></a>

## FStreamingGenerationProxyErrorHandler::OnInvalidHLODLayer

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.cpp, строка 81 · function

```
void FStreamingGenerationProxyErrorHandler::OnInvalidHLODLayer(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

Передаёт управление InnerErrorHandler->OnInvalidHLODLayer с аргументами ActorDescView. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает InnerErrorHandler->OnInvalidHLODLayer(ActorDescView)
```

<a id="sym-1362072"></a>

## FStreamingGenerationProxyErrorHandler::OnUnsupportedHLODLayer

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.cpp, строка 86 · function

```
void FStreamingGenerationProxyErrorHandler::OnUnsupportedHLODLayer(const IWorldPartitionActorDescInstanceView & ActorDescView,const UHLODLayer * HLODLayer,EHLODLayerUnsupportedReason Reason)
```

Передаёт управление InnerErrorHandler->OnUnsupportedHLODLayer с аргументами ActorDescView, HLODLayer, Reason. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает InnerErrorHandler->OnUnsupportedHLODLayer(ActorDescView, HLODLayer, Reason)
```

<a id="sym-1362073"></a>

## FStreamingGenerationProxyErrorHandler::OnRejectedActorDescViewMutator

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationProxyErrorHandler.cpp, строка 91 · function

```
void FStreamingGenerationProxyErrorHandler::OnRejectedActorDescViewMutator(const IWorldPartitionActorDescInstanceView & ActorDescView,const FActorDescViewMutator & RejectedOverrides,EActorDescViewMutatorRejectedReason Reason)
```

Передаёт управление InnerErrorHandler->OnRejectedActorDescViewMutator с аргументами ActorDescView, RejectedOverrides, Reason. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает InnerErrorHandler->OnRejectedActorDescViewMutator(ActorDescView, RejectedOverrides, Reason)
```

<a id="sym-1362074"></a>

## ITokenizedMessageErrorHandler::OnInvalidRuntimeGrid

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.cpp, строка 17 · function

```
void ITokenizedMessageErrorHandler::OnInvalidRuntimeGrid(const IWorldPartitionActorDescInstanceView & ActorDescView,FName GridName)
```

AST · строки 17–27

```
19 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error);
20 Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_Actor", "Actor"))) ->AddToken(FActorToken::Create(ActorDescView.GetActorSoftPath().ToString(), ActorDescView.GetGuid(), FText::FromString(GetActorName(ActorDescView)))) ->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_HaveInvalidRuntimeGrid", "has an invalid runtime grid"))) ->AddToken(FTextToken::Create(FText::FromName(GridName))) ->AddToken(FMapErrorToken::Create(TEXT("WorldPartition_InvalidRuntimeGrid_CheckForErrors")))
26 Вызывает HandleTokenizedMessage(MoveTemp(Message))
```

<a id="sym-1362075"></a>

## ITokenizedMessageErrorHandler::OnInvalidReference

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.cpp, строка 29 · function

```
void ITokenizedMessageErrorHandler::OnInvalidReference(const IWorldPartitionActorDescInstanceView & ActorDescView,const FGuid & ReferenceGuid,IWorldPartitionActorDescInstanceView * ReferenceActorDescView)
```

AST · строки 29–48

```
31 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error);
32 Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_Actor", "Actor"))) ->AddToken(FActorToken::Create(ActorDescView.GetActorSoftPath().ToString(), ActorDescView.GetGuid(), FText::FromString(GetActorName(ActorDescView)))) ->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_HaveMissingRefsTo", "has an invalid reference to")))
36 Если (ReferenceActorDescView)
38   Вызывает Message->AddToken(FActorToken::Create(ReferenceActorDescView->GetActorSoftPath().ToString(), ReferenceActorDescView->GetGuid(), FText::FromString(GetActorName(*ReferenceActorDescView))))
40 Иначе
42   Вызывает Message->AddToken(FTextToken::Create(FText::FromString(ReferenceGuid.ToString())))
45 Вызывает Message->AddToken(FMapErrorToken::Create(TEXT("WorldPartition_MissingActorReference_CheckForErrors")))
47 Вызывает HandleTokenizedMessage(MoveTemp(Message))
```

<a id="sym-1362076"></a>

## ITokenizedMessageErrorHandler::OnInvalidReferenceGridPlacement

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.cpp, строка 50 · function

```
void ITokenizedMessageErrorHandler::OnInvalidReferenceGridPlacement(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

AST · строки 50–65

```
52 Объявляет — const FText SpatiallyLoadedActor(LOCTEXT("TokenMessage_WorldPartition_SpatiallyLoadedActor", "Spatially loaded actor"));
53 Объявляет — const FText NonSpatiallyLoadedActor(LOCTEXT("TokenMessage_WorldPartition_NonSpatiallyLoadedActor", "Non-spatially loaded actor"));
54 Объявляет — const EMessageSeverity::Type MessageSeverity = ActorDescView.GetIsSpatiallyLoaded() ? EMessageSeverity::Warning : EMessageSeverity::Error;
56 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(MessageSeverity);
57 Вызывает Message->AddToken(FTextToken::Create(ActorDescView.GetIsSpatiallyLoaded() ? SpatiallyLoadedActor : NonSpatiallyLoadedActor)) ->AddToken(FActorToken::Create(ActorDescView.GetActorSoftPath().ToString(), ActorDescView.GetGuid(), FText::FromString(GetActorName(ActorDescView)))) ->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_References", "references"))) ->AddToken(FTextToken::Create(ReferenceActorDescView.GetIsSpatiallyLoaded() ? SpatiallyLoadedActor : NonSpatiallyLoadedActor)) ->AddToken(FActorToken::Create(ReferenceActorDescView.GetActorSoftPath().ToString(), ReferenceActorDescView.GetGuid(), FText::FromString(GetActorName(ReferenceActorDescView)))) ->AddToken(FMapErrorToken::Create(TEXT("WorldPartition_StreamedActorReferenceAlwaysLoadedActor_CheckForErrors")))
64 Вызывает HandleTokenizedMessage(MoveTemp(Message))
```

<a id="sym-1362077"></a>

## ITokenizedMessageErrorHandler::OnInvalidReferenceDataLayers

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.cpp, строка 67 · function

```
void ITokenizedMessageErrorHandler::OnInvalidReferenceDataLayers(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView,EDataLayerInvalidReason Reason)
```

AST · строки 67–90

```
69 Объявляет — FText ReasonText;
71 Выбор ветви — switch (Reason)
73   Ветка EDataLayerInvalidReason::ReferencedActorDifferentRuntimeDataLayers
74     Записывает в ReasonText значение LOCTEXT("TokenMessage_WorldPartition_ReferenceActorInOtherDataLayers", "references an actor in a different set of runtime data layers")
75     Выходит из ближайшего цикла или switch — break;
76   Ветка EDataLayerInvalidReason::ReferencedActorDifferentExternalDataLayer
77     Записывает в ReasonText значение LOCTEXT("TokenMessage_WorldPartition_ReferenceActorInOtherExternalDataLayer", "references an actor assigned to a different external data layer")
78     Выходит из ближайшего цикла или switch — break;
79 Операция — ;
81 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error);
83 Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_Actor", "Actor"))) ->AddToken(FActorToken::Create(ActorDescView.GetActorSoftPath().ToString(), ActorDescView.GetGuid(), FText::FromString(GetActorName(ActorDescView)))) ->AddToken(FTextToken::Create(ReasonText)) ->AddToken(FActorToken::Create(ReferenceActorDescView.GetActorSoftPath().ToString(), ReferenceActorDescView.GetGuid(), FText::FromString(GetActorName(ReferenceActorDescView)))) ->AddToken(FMapErrorToken::Create(TEXT("WorldPartition_ActorInvalidReferenceDataLayers_CheckForErrors")))
89 Вызывает HandleTokenizedMessage(MoveTemp(Message))
```

<a id="sym-1362078"></a>

## ITokenizedMessageErrorHandler::OnInvalidReferenceRuntimeGrid

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.cpp, строка 92 · function

```
void ITokenizedMessageErrorHandler::OnInvalidReferenceRuntimeGrid(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

AST · строки 92–102

```
94 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error);
95 Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_Actor", "Actor"))) ->AddToken(FActorToken::Create(ActorDescView.GetActorSoftPath().ToString(), ActorDescView.GetGuid(), FText::FromString(GetActorName(ActorDescView)))) ->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_ReferenceActorInOtherRuntimeGrid", "references an actor in a different runtime grid"))) ->AddToken(FActorToken::Create(ReferenceActorDescView.GetActorSoftPath().ToString(), ReferenceActorDescView.GetGuid(), FText::FromString(GetActorName(ReferenceActorDescView)))) ->AddToken(FMapErrorToken::Create(TEXT("WorldPartition_ActorReferenceActorInAnotherRuntimeGrid_CheckForErrors")))
101 Вызывает HandleTokenizedMessage(MoveTemp(Message))
```

<a id="sym-1362079"></a>

## ITokenizedMessageErrorHandler::OnDataLayersLoadFilterMismatch

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.cpp, строка 104 · function

```
void ITokenizedMessageErrorHandler::OnDataLayersLoadFilterMismatch(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

AST · строки 104–113

```
106 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error);
107 Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_Actor", "Actor"))) ->AddToken(FActorToken::Create(ActorDescView.GetActorSoftPath().ToString(), ActorDescView.GetGuid(), FText::FromString(GetActorName(ActorDescView)))) ->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_ContainsRuntimeDataLayersWithDifferentTypesOfLoadFilter", "contains runtime data layers with different types of Load Filter"))) ->AddToken(FMapErrorToken::Create(TEXT("WorldPartition_DataLayersLoadFilterMismatch_CheckForErrors")))
112 Вызывает HandleTokenizedMessage(MoveTemp(Message))
```

<a id="sym-1362080"></a>

## ITokenizedMessageErrorHandler::OnInvalidWorldReference

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.cpp, строка 115 · function

```
void ITokenizedMessageErrorHandler::OnInvalidWorldReference(const IWorldPartitionActorDescInstanceView & ActorDescView,EWorldReferenceInvalidReason Reason)
```

AST · строки 115–134

```
117 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error);
119 Выбор ветви — switch(Reason)
121   Ветка EWorldReferenceInvalidReason::ReferencedActorIsSpatiallyLoaded
122     Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_WorldReferenceSpatiallyLoadedActor", "World references spatially loaded actor"))) ->AddToken(FActorToken::Create(ActorDescView.GetActorSoftPath().ToString(), ActorDescView.GetGuid(), FText::FromString(GetActorName(ActorDescView)))) ->AddToken(FMapErrorToken::Create(TEXT("WorldPartition_WorldReferenceSpatiallyLoadedActor_CheckForErrors")))
125     Выходит из ближайшего цикла или switch — break;
126   Ветка EWorldReferenceInvalidReason::ReferencedActorHasDataLayers
127     Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_WorldReferenceActorWithDataLayers", "World references actor with data layers"))) ->AddToken(FActorToken::Create(ActorDescView.GetActorSoftPath().ToString(), ActorDescView.GetGuid(), FText::FromString(GetActorName(ActorDescView)))) ->AddToken(FMapErrorToken::Create(TEXT("WorldPartition_WorldReferenceActorWithDataLayers_CheckForErrors")))
130     Выходит из ближайшего цикла или switch — break;
133 Вызывает HandleTokenizedMessage(MoveTemp(Message))
```

<a id="sym-1362081"></a>

## ITokenizedMessageErrorHandler::OnInvalidReferenceDataLayerAsset

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.cpp, строка 136 · function

```
void ITokenizedMessageErrorHandler::OnInvalidReferenceDataLayerAsset(const UDataLayerInstanceWithAsset * DataLayerInstance)
```

AST · строки 136–145

```
138 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error);
139 Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_DataLayers_DataLayer", "Data layer"))) ->AddToken(FUObjectToken::Create(DataLayerInstance)) ->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_DataLayers_NullAsset", "Does not have Data Layer Asset"))) ->AddToken(FMapErrorToken::Create(TEXT("DataLayers_InvalidAsset_CheckForErrors")))
144 Вызывает HandleTokenizedMessage(MoveTemp(Message))
```

<a id="sym-1362082"></a>

## ITokenizedMessageErrorHandler::OnInvalidDataLayerAssetType

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.cpp, строка 147 · function

```
void ITokenizedMessageErrorHandler::OnInvalidDataLayerAssetType(const UDataLayerInstanceWithAsset * DataLayerInstance,const UDataLayerAsset * DataLayerAsset)
```

AST · строки 147–158

```
149 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error);
150 Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_DataLayers_DataLayer", "Data layer"))) ->AddToken(FUObjectToken::Create(DataLayerInstance)) ->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_DataLayers_InvalidAssetType_NotCompatible", "is not compatible with its Data Layer Asset"))) ->AddToken(FUObjectToken::Create(DataLayerAsset)) ->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_DataLayers_InvalidAssetType_type", "type"))) ->AddToken(FMapErrorToken::Create(TEXT("DataLayers_InvalidDataLayerAssetType_CheckForErrors")))
157 Вызывает HandleTokenizedMessage(MoveTemp(Message))
```

<a id="sym-1362083"></a>

## ITokenizedMessageErrorHandler::OnDataLayerHierarchyTypeMismatch

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.cpp, строка 160 · function

```
void ITokenizedMessageErrorHandler::OnDataLayerHierarchyTypeMismatch(const UDataLayerInstance * DataLayerInstance,const UDataLayerInstance * Parent,EDataLayerHierarchyInvalidReason Reason)
```

AST · строки 160–185

```
162 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error);
164 Выбор ветви — switch (Reason)
166   Ветка EDataLayerHierarchyInvalidReason::ClientOnlyDataLayerCantBeChild
167   Ветка EDataLayerHierarchyInvalidReason::ServerOnlyDataLayerCantBeChild
168     Вызывает Message->AddToken(FTextToken::Create((Reason == EDataLayerHierarchyInvalidReason::ClientOnlyDataLayerCantBeChild) ? LOCTEXT("TokenMessage_DataLayers_ClientOnlyDataLayer", "Client-Only Data Layer") : LOCTEXT("TokenMessage_DataLayers_ServerOnlyDataLayer", "Server-Only Data Layer"))) ->AddToken(FTextToken::Create(FText::FromString(DataLayerInstance->GetDataLayerShortName()))) ->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_DataLayers_CantBeChild", "can't be child of"))) ->AddToken(FTextToken::Create(FText::FromString(Parent->GetDataLayerShortName()))) ->AddToken(FMapErrorToken::Create(TEXT("DataLayers_HierarchyTypeMismatch_CheckForErrors")))
173     Выходит из ближайшего цикла или switch — break;
174   Ветка EDataLayerHierarchyInvalidReason::IncompatibleDataLayerType
175     Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_DataLayers_DataLayer", "Data layer"))) ->AddToken(FTextToken::Create(FText::FromString(DataLayerInstance->GetDataLayerShortName()))) ->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_DataLayers_IsEditor", "is Editor but its parent data layer"))) ->AddToken(FTextToken::Create(FText::FromString(Parent->GetDataLayerShortName()))) ->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_DataLayers_IsRuntime", "is Runtime"))) ->AddToken(FMapErrorToken::Create(TEXT("DataLayers_HierarchyTypeMismatch_CheckForErrors")))
181     Выходит из ближайшего цикла или switch — break;
184 Вызывает HandleTokenizedMessage(MoveTemp(Message))
```

<a id="sym-1362084"></a>

## ITokenizedMessageErrorHandler::OnInvalidWorldDataLayersReference

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.cpp, строка 187 · function

```
void ITokenizedMessageErrorHandler::OnInvalidWorldDataLayersReference(const AWorldDataLayers * WorldDataLayers,const UDataLayerInstance * DataLayerInstance,const FText & Reason)
```

AST · строки 187–199

```
189 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error);
190 Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_DataLayers_Actor", "Actor"))) ->AddToken(FTextToken::Create(FText::FromString(WorldDataLayers->GetName()))) ->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_DataLayers_CantReferenceDataLayer", "can't reference data layer"))) ->AddToken(FTextToken::Create(FText::FromString(DataLayerInstance->GetDataLayerShortName()))) ->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_DataLayers_AssetReferenceRestrictions", "because of asset reference restrictions"))) ->AddToken(FTextToken::Create(Reason)) ->AddToken(FMapErrorToken::Create(TEXT("DataLayers_HierarchyTypeMismatch_CheckForErrors")))
198 Вызывает HandleTokenizedMessage(MoveTemp(Message))
```

<a id="sym-1362085"></a>

## ITokenizedMessageErrorHandler::OnDataLayerAssetConflict

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.cpp, строка 201 · function

```
void ITokenizedMessageErrorHandler::OnDataLayerAssetConflict(const UDataLayerInstanceWithAsset * DataLayerInstance,const UDataLayerInstanceWithAsset * ConflictingDataLayerInstance)
```

AST · строки 201–213

```
203 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error);
204 Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_DataLayers_DataLayerInstance", "Data layer Instance"))) ->AddToken(FUObjectToken::Create(DataLayerInstance)) ->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_DataLayers_AndDataLayerInstance", "and Data Layer Instance"))) ->AddToken(FUObjectToken::Create(ConflictingDataLayerInstance)) ->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_DataLayers_BothReferencing", "are both referencing Data Layer Asset"))) ->AddToken(FUObjectToken::Create(DataLayerInstance->GetAsset())) ->AddToken(FMapErrorToken::Create(TEXT("DataLayers_AssetConflict_CheckForErrors")))
212 Вызывает HandleTokenizedMessage(MoveTemp(Message))
```

<a id="sym-1362086"></a>

## ITokenizedMessageErrorHandler::OnActorNeedsResave

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.cpp, строка 215 · function

```
void ITokenizedMessageErrorHandler::OnActorNeedsResave(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

AST · строки 215–223

```
217 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Info);
218 Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_ActorNeedsResave", "Actor needs resave"))) ->AddToken(FActorToken::Create(ActorDescView.GetActorSoftPath().ToString(), ActorDescView.GetGuid(), FText::FromString(GetActorName(ActorDescView)))) ->AddToken(FMapErrorToken::Create(TEXT("WorldPartition_ActorNeedsResave_CheckForErrors")))
222 Вызывает HandleTokenizedMessage(MoveTemp(Message))
```

<a id="sym-1362087"></a>

## ITokenizedMessageErrorHandler::OnLevelInstanceInvalidWorldAsset

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.cpp, строка 225 · function

```
void ITokenizedMessageErrorHandler::OnLevelInstanceInvalidWorldAsset(const IWorldPartitionActorDescInstanceView & ActorDescView,FName WorldAsset,ELevelInstanceInvalidReason Reason)
```

AST · строки 225–266

```
227 Объявляет — FSoftObjectPath ActorPath(ActorDescView.GetActorSoftPath());
228 Объявляет — EMessageSeverity::Type MessageSeverity = EMessageSeverity::Info;
229 Объявляет — FText ReasonText;
231 Выбор ветви — switch (Reason)
233   Ветка ELevelInstanceInvalidReason::WorldAssetNotFound
234     Записывает в MessageSeverity значение EMessageSeverity::Error
235     Записывает в ReasonText значение LOCTEXT("TokenMessage_WorldPartition_HasInvalidWorldAsset", "has an invalid world asset")
236     Выходит из ближайшего цикла или switch — break;
237   Ветка ELevelInstanceInvalidReason::WorldAssetDontContainActorsMetadata
238     Записывает в MessageSeverity значение EMessageSeverity::Error
239     Записывает в ReasonText значение LOCTEXT("TokenMessage_WorldPartition_WorldAssetIsNotUsingExternalActors", "is not using external actors, resave level to add compatibility")
240     Выходит из ближайшего цикла или switch — break;
241   Ветка ELevelInstanceInvalidReason::WorldAssetIncompatiblePartitioned
242     Записывает в MessageSeverity значение EMessageSeverity::Error
243     Записывает в ReasonText значение LOCTEXT("TokenMessage_WorldPartition_WorldAssetIsPartitionedIncompatible", "is partitioned but not marked as compatible")
244     Выходит из ближайшего цикла или switch — break;
245   Ветка ELevelInstanceInvalidReason::WorldAssetHasInvalidContainer
246     Записывает в MessageSeverity значение EMessageSeverity::Error
247     Записывает в ReasonText значение LOCTEXT("TokenMessage_WorldPartition_WorldAssetHasInvalidContainer", "has an invalid container")
248     Выходит из ближайшего цикла или switch — break;
249   Ветка ELevelInstanceInvalidReason::CirculalReference
250     Записывает в MessageSeverity значение EMessageSeverity::Error
251     Записывает в ReasonText значение LOCTEXT("TokenMessage_WorldPartition_WorldAssetHasCircularReference", "has a circular reference")
252     Выходит из ближайшего цикла или switch — break;
253 Операция — ;
255 Объявляет — const FString WorldAssetStr = WorldAsset.ToString();
256 Объявляет — const FString WorldAssetPath = WorldAssetStr + TEXT(".") + FPackageName::GetShortName(WorldAssetStr);
258 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(MessageSeverity);
259 Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_LevelInstance", "Level Instance"))) ->AddToken(FTextToken::Create(FText::FromString(GetActorName(ActorDescView)))) ->AddToken(FTextToken::Create(ReasonText)) ->AddToken(FAssetNameToken::Create(WorldAssetPath)) ->AddToken(FMapErrorToken::Create(TEXT("WorldPartition_LevelInstanceInvalidWorldAsset_CheckForErrors")))
265 Вызывает HandleTokenizedMessage(MoveTemp(Message))
```

<a id="sym-1362088"></a>

## ITokenizedMessageErrorHandler::OnInvalidActorFilterReference

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.cpp, строка 268 · function

```
void ITokenizedMessageErrorHandler::OnInvalidActorFilterReference(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

AST · строки 268–278

```
270 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error);
271 Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_Actor", "Actor"))) ->AddToken(FActorToken::Create(ReferenceActorDescView.GetActorSoftPath().ToString(), ReferenceActorDescView.GetGuid(), FText::FromString(GetActorName(ReferenceActorDescView)))) ->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_ActorFilterFailed", "will not be filtered out because it is referenced by actor"))) ->AddToken(FActorToken::Create(ActorDescView.GetActorSoftPath().ToString(), ActorDescView.GetGuid(), FText::FromString(GetActorName(ActorDescView)))) ->AddToken(FMapErrorToken::Create(TEXT("WorldPartition_MissingActorReference_CheckForErrors")))
277 Вызывает HandleTokenizedMessage(MoveTemp(Message))
```

<a id="sym-1362089"></a>

## ITokenizedMessageErrorHandler::OnInvalidHLODLayer

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.cpp, строка 280 · function

```
void ITokenizedMessageErrorHandler::OnInvalidHLODLayer(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

AST · строки 280–290

```
282 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Warning);
283 Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_Actor", "Actor"))) ->AddToken(FActorToken::Create(ActorDescView.GetActorSoftPath().ToString(), ActorDescView.GetGuid(), FText::FromString(GetActorName(ActorDescView)))) ->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_HaveInvalidHLODLayer", "has an invalid HLOD layer"))) ->AddToken(FAssetNameToken::Create(ActorDescView.GetHLODLayer().ToString())) ->AddToken(FMapErrorToken::Create(TEXT("WorldPartition_InvalidActorHLODLayer_CheckForErrors")))
289 Вызывает HandleTokenizedMessage(MoveTemp(Message))
```

<a id="sym-1362090"></a>

## ITokenizedMessageErrorHandler::OnUnsupportedHLODLayer

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.cpp, строка 292 · function

```
void ITokenizedMessageErrorHandler::OnUnsupportedHLODLayer(const IWorldPartitionActorDescInstanceView & ActorDescView,const UHLODLayer * HLODLayer,EHLODLayerUnsupportedReason Reason)
```

AST · строки 292–308

```
294 Объявляет — FText LayerTypeText = HLODLayer ? StaticEnum<EHLODLayerType>()->GetDisplayNameTextByValue((int64)HLODLayer->GetLayerType()) : FText::FromString(TEXT("Unknown"));
296 Выбор ветви — switch (Reason)
298   Ветка EHLODLayerUnsupportedReason::ActorClassUnsupportedByLayerType
299     Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Warning);
300     Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_Actor", "Actor"))) ->AddToken(FActorToken::Create(ActorDescView.GetActorSoftPath().ToString(), ActorDescView.GetGuid(), FText::FromString(GetActorName(ActorDescView)))) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("TokenMessage_WorldPartition_ActorClassUnsupportedByLayerType_Warning", "of class '{0}' is unsupported by HLOD Layer"), FText::FromString(ActorDescView.GetActorNativeClass()->GetName())))) ->AddToken(FAssetNameToken::Create(ActorDescView.GetHLODLayer().ToString())) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("TokenMessage_WorldPartition_ActorClassUnsupportedByLayerType_LayerType", "of type '{0}'"), LayerTypeText)))
305     Вызывает HandleTokenizedMessage(MoveTemp(Message))
306     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1362091"></a>

## ITokenizedMessageErrorHandler::OnRejectedActorDescViewMutator

Source/Runtime/Engine/Private/WorldPartition/ErrorHandling/WorldPartitionStreamingGenerationTokenizedMessageErrorHandler.cpp, строка 310 · function

```
void ITokenizedMessageErrorHandler::OnRejectedActorDescViewMutator(const IWorldPartitionActorDescInstanceView & ActorDescView,const FActorDescViewMutator & RejectedOverrides,EActorDescViewMutatorRejectedReason Reason)
```

AST · строки 310–334

```
312 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Warning);
313 Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_MutatorRejected", "Mutator override rejected: cannot set actor"))) ->AddToken(FActorToken::Create(ActorDescView.GetActorSoftPath().ToString(), ActorDescView.GetGuid(), FText::FromString(GetActorName(ActorDescView))))
316 Выбор ветви — switch (Reason)
318   Ветка EActorDescViewMutatorRejectedReason::DivergesClusterRuntimeGrid
319     Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_MutatorRejected_RuntimeGridTo", "RuntimeGrid to"))) ->AddToken(FTextToken::Create(FText::FromName(RejectedOverrides.RuntimeGrid.GetValue()))) ->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_MutatorRejected_WouldSplitCluster", "because it would split a reference-connected cluster")))
322     Выходит из ближайшего цикла или switch — break;
323   Ветка EActorDescViewMutatorRejectedReason::DivergesClusterIsSpatiallyLoaded
324     Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_MutatorRejected_IsSpatiallyLoadedTo", "IsSpatiallyLoaded to"))) ->AddToken(FTextToken::Create(RejectedOverrides.bIsSpatiallyLoaded.GetValue() ? LOCTEXT("TokenMessage_WorldPartition_True", "true") : LOCTEXT("TokenMessage_WorldPartition_False", "false"))) ->AddToken(FTextToken::Create(LOCTEXT("TokenMessage_WorldPartition_MutatorRejected_WouldSplitCluster", "because it would split a reference-connected cluster")))
329     Выходит из ближайшего цикла или switch — break;
332 Вызывает Message->AddToken(FMapErrorToken::Create(TEXT("WorldPartition_ActorDescViewMutatorRejected_CheckForErrors")))
333 Вызывает HandleTokenizedMessage(MoveTemp(Message))
```

<a id="sym-1362092"></a>

## FWorldPartitionActorFilter::~FWorldPartitionActorFilter

Source/Runtime/Engine/Private/WorldPartition/Filter/WorldPartitionActorFilter.cpp, строка 15 · function

```
FWorldPartitionActorFilter::~FWorldPartitionActorFilter()
```

AST · строки 15–20

```
17 Ветка препроцессора — #if WITH_EDITORONLY_DATA
18   Вызывает ClearChildFilters()
```

<a id="sym-1362093"></a>

## FWorldPartitionActorFilter::FWorldPartitionActorFilter

Source/Runtime/Engine/Private/WorldPartition/Filter/WorldPartitionActorFilter.cpp, строка 22 · function

```
FWorldPartitionActorFilter::FWorldPartitionActorFilter(const FWorldPartitionActorFilter & Other)
```

AST · строки 22–25

```
24 Записывает в *this значение Other
```

<a id="sym-1362094"></a>

## FWorldPartitionActorFilter::FWorldPartitionActorFilter

Source/Runtime/Engine/Private/WorldPartition/Filter/WorldPartitionActorFilter.cpp, строка 26 · function

```
FWorldPartitionActorFilter::FWorldPartitionActorFilter(FWorldPartitionActorFilter && Other)
```

AST · строки 26–29

```
28 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1362095"></a>

## FWorldPartitionActorFilter::operator =

Source/Runtime/Engine/Private/WorldPartition/Filter/WorldPartitionActorFilter.cpp, строка 31 · function

```
FWorldPartitionActorFilter & FWorldPartitionActorFilter::operator =(const FWorldPartitionActorFilter & Other)
```

Границы Ctags · строки 31–44

```
33 Ветка препроцессора — #if WITH_EDITORONLY_DATA
34   Записывает в Parent значение nullptr
35   Записывает в DisplayName значение Other.DisplayName
36   Записывает в DataLayerFilters значение Other.DataLayerFilters
37   Вызывает ClearChildFilters()
38   Перебор — for (const auto& [ActorGuid, FilterPtr] : Other.ChildFilters)
40     Вызывает AddChildFilter(ActorGuid, new FWorldPartitionActorFilter(*FilterPtr))
43 Возвращает *this
```

<a id="sym-1362096"></a>

## FWorldPartitionActorFilter::operator =

Source/Runtime/Engine/Private/WorldPartition/Filter/WorldPartitionActorFilter.cpp, строка 46 · function

```
FWorldPartitionActorFilter & FWorldPartitionActorFilter::operator =(FWorldPartitionActorFilter && Other)
```

Границы Ctags · строки 46–60

```
48 Ветка препроцессора — #if WITH_EDITORONLY_DATA
49   Записывает в Parent значение nullptr
50   Записывает в DisplayName значение MoveTemp(Other.DisplayName)
51   Записывает в DataLayerFilters значение MoveTemp(Other.DataLayerFilters)
52   Вызывает ClearChildFilters()
53   Записывает в ChildFilters значение MoveTemp(Other.ChildFilters)
54   Перебор — for (const auto& [ActorGuid, FilterPtr] : ChildFilters)
56     Записывает в FilterPtr->Parent значение this
59 Возвращает *this
```

<a id="sym-1362097"></a>

## FWorldPartitionActorFilter::RequestFilterRefresh

Source/Runtime/Engine/Private/WorldPartition/Filter/WorldPartitionActorFilter.cpp, строка 63 · function

```
void FWorldPartitionActorFilter::RequestFilterRefresh(bool bIsFromUserChange)
```

Передаёт управление IWorldPartitionActorLoaderInterface::RefreshLoadedState с аргументами bIsFromUserChange. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает IWorldPartitionActorLoaderInterface::RefreshLoadedState(bIsFromUserChange)
```

<a id="sym-1362098"></a>

## FWorldPartitionActorFilter::AddChildFilter

Source/Runtime/Engine/Private/WorldPartition/Filter/WorldPartitionActorFilter.cpp, строка 68 · function

```
void FWorldPartitionActorFilter::AddChildFilter(const FGuid & InGuid,FWorldPartitionActorFilter * InChildFilter)
```

AST · строки 68–72

```
70 Записывает в InChildFilter->Parent значение this
71 Вызывает ChildFilters.Add(InGuid, InChildFilter)
```

<a id="sym-1362099"></a>

## FWorldPartitionActorFilter::RemoveChildFilter

Source/Runtime/Engine/Private/WorldPartition/Filter/WorldPartitionActorFilter.cpp, строка 74 · function

```
void FWorldPartitionActorFilter::RemoveChildFilter(const FGuid & InGuid)
```

AST · строки 74–81

```
76 Объявляет — FWorldPartitionActorFilter* ChildFilter = nullptr;
77 Если (ChildFilters.RemoveAndCopyValue(InGuid, ChildFilter))
79   Операция — delete ChildFilter
```

<a id="sym-1362100"></a>

## FWorldPartitionActorFilter::ClearChildFilters

Source/Runtime/Engine/Private/WorldPartition/Filter/WorldPartitionActorFilter.cpp, строка 83 · function

```
void FWorldPartitionActorFilter::ClearChildFilters()
```

AST · строки 83–90

```
85 Перебор — for (auto& [ActorGuid, ChildFilter] : ChildFilters)
87   Операция — delete ChildFilter
89 Вызывает ChildFilters.Empty()
```

<a id="sym-1362101"></a>

## FWorldPartitionActorFilter::Override

Source/Runtime/Engine/Private/WorldPartition/Filter/WorldPartitionActorFilter.cpp, строка 92 · function

```
void FWorldPartitionActorFilter::Override(const FWorldPartitionActorFilter & Other)
```

AST · строки 92–109

```
94 Перебор — for (const auto& [AssetPath, OtherDataLayerFilter] : Other.DataLayerFilters)
96   Если (FDataLayerFilter* ExistingFilter = DataLayerFilters.Find(AssetPath))
98     Записывает в ExistingFilter->bIncluded значение OtherDataLayerFilter.bIncluded
102 Перебор — for (const auto& [ActorGuid, OtherFilter] : Other.GetChildFilters())
104   Если (FWorldPartitionActorFilter** ExistingFilter = ChildFilters.Find(ActorGuid))
106     Вызывает (*ExistingFilter)->Override(*OtherFilter)
```

<a id="sym-1362102"></a>

## FWorldPartitionActorFilter::operator ==

Source/Runtime/Engine/Private/WorldPartition/Filter/WorldPartitionActorFilter.cpp, строка 111 · function

```
bool FWorldPartitionActorFilter::operator ==(const FWorldPartitionActorFilter & Other) const
```

AST · строки 111–149

```
113 Если (DataLayerFilters.Num() != Other.DataLayerFilters.Num() || ChildFilters.Num() != Other.ChildFilters.Num())
115   Возвращает false
118 Перебор — for (const auto& [AssetPath, DataLayerFilter] : DataLayerFilters)
120   Если (const FDataLayerFilter* OtherDataLayerFilter = Other.DataLayerFilters.Find(AssetPath))
122     Если (DataLayerFilter.bIncluded != OtherDataLayerFilter->bIncluded)
124       Возвращает false
127   Иначе
129     Возвращает false
133 Перебор — for (const auto& [ActorGuid, WorldPartitionActorFilter] : ChildFilters)
135   Если (const FWorldPartitionActorFilter*const* OtherChildFilter = Other.GetChildFilters().Find(ActorGuid))
137     Если (*WorldPartitionActorFilter != **OtherChildFilter)
139       Возвращает false
142   Иначе
144     Возвращает false
148 Возвращает true
```

<a id="sym-1362103"></a>

## FWorldPartitionActorFilter::Serialize

Source/Runtime/Engine/Private/WorldPartition/Filter/WorldPartitionActorFilter.cpp, строка 151 · function

```
bool FWorldPartitionActorFilter::Serialize(FArchive & Ar)
```

AST · строки 151–221

```
153 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
155 Объявляет — uint32 DataLayerFilterCount = DataLayerFilters.Num();
156 Операция — Ar << DataLayerFilterCount
158 Если (Ar.IsLoading())
160   Вызывает DataLayerFilters.Empty(DataLayerFilterCount)
162   Цикл — for (uint32 i = 0; i < DataLayerFilterCount; ++i)
164     Объявляет — FSoftObjectPath AssetPath;
166     Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WorldPartitionActorDescSerializeSoftObjectPathSupport || Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::WorldPartitionActorFilterStringAssetPath)
169       Объявляет — FString AssetPathStr;
170       Операция — Ar << AssetPathStr
171       Записывает в AssetPath значение FSoftObjectPath(AssetPathStr)
173     Иначе
175       Операция — Ar << AssetPath
177     Вызывает UAssetRegistryHelpers::FixupRedirectedAssetPath(AssetPath)
179     Объявляет — bool bIncluded;
180     Операция — Ar << bIncluded
182     Записывает в DataLayerFilters.Add(AssetPath).bIncluded значение bIncluded
185 Иначе
187   Перебор — for (auto& [AssetPath, DataLayerFilter] : DataLayerFilters)
189     Объявляет — FString AssetPathStr = AssetPath.ToString();
190     Операция — Ar << AssetPathStr << DataLayerFilter.bIncluded
194 Объявляет — uint32 ChildFilterCount = ChildFilters.Num();
195 Операция — Ar << ChildFilterCount
197 Если (Ar.IsLoading())
200   Вызывает ClearChildFilters()
202   Цикл — for (uint32 i = 0; i < ChildFilterCount; ++i)
204     Объявляет — FGuid ActorGuid;
205     Операция — Ar << ActorGuid
206     Объявляет — FWorldPartitionActorFilter* ChildFilter = new FWorldPartitionActorFilter();
207     Операция — Ar << *ChildFilter
208     Вызывает AddChildFilter(ActorGuid, ChildFilter)
211 Иначе
213   Перебор — for (auto& [ActorGuid, ChildFilter] : ChildFilters)
215     Операция — Ar << ActorGuid
216     Операция — Ar << *ChildFilter
220 Возвращает true
```

<a id="sym-1362104"></a>

## operator <<

Source/Runtime/Engine/Private/WorldPartition/Filter/WorldPartitionActorFilter.cpp, строка 223 · function

```
FArchive & operator <<(FArchive & Ar,FWorldPartitionActorFilter & Filter)
```

Границы Ctags · строки 223–227

```
225 Вызывает Filter.Serialize(Ar)
226 Возвращает Ar
```

<a id="sym-1362105"></a>

## FWorldPartitionActorFilter::ToString

Source/Runtime/Engine/Private/WorldPartition/Filter/WorldPartitionActorFilter.cpp, строка 229 · function

```
FString FWorldPartitionActorFilter::ToString() const
```

AST · строки 229–239

```
231 Объявляет — FString ReturnValue;
232 Объявляет — FWorldPartitionActorFilter Default;
233 Если (ExportTextItem(ReturnValue, Default, nullptr, 0, nullptr))
235   Возвращает ReturnValue
238 Возвращает FString()
```

<a id="sym-1362106"></a>

## FWorldPartitionActorFilter::ExportTextItem

Source/Runtime/Engine/Private/WorldPartition/Filter/WorldPartitionActorFilter.cpp, строка 241 · function

```
bool FWorldPartitionActorFilter::ExportTextItem(FString & ValueStr,FWorldPartitionActorFilter const & DefaultValue,UObject * ParentObject,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 241–294

```
243 Объявляет — const uint32 OriginalLen = ValueStr.Len();
244 Объявляет — const FSoftObjectPath DefaultPath;
246 Обновляет ValueStr операцией += с TEXT("(")
247 Объявляет — bool bFirst = true;
249 Перебор — for (const auto& [AssetPath, DataLayerFilter] : DataLayerFilters)
251   Если (!bFirst)
253     Обновляет ValueStr операцией += с TEXT(",")
255   Записывает в bFirst значение false
257   Если (!AssetPath.ExportTextItem(ValueStr, DefaultPath, ParentObject, PortFlags, ExportRootScope))
259     Вызывает ValueStr.LeftInline(OriginalLen)
260     Возвращает false
263   Обновляет ValueStr операцией += с TEXT(";")
264   Обновляет ValueStr операцией += с DataLayerFilter.bIncluded ? TEXT("1") : TEXT("0")
266 Обновляет ValueStr операцией += с TEXT(")(")
268 Записывает в bFirst значение true
269 Объявляет — const FGuid DefaultGuid;
270 Перебор — for (const auto& [ActorGuid, WorldPartitionActorFilter] : ChildFilters)
272   Если (!bFirst)
274     Обновляет ValueStr операцией += с TEXT(",")
276   Записывает в bFirst значение false
278   Если (!ActorGuid.ExportTextItem(ValueStr, DefaultGuid, ParentObject, PortFlags, ExportRootScope))
280     Вызывает ValueStr.LeftChopInline(OriginalLen)
281     Возвращает false
283   Обновляет ValueStr операцией += с TEXT(";")
285   Если (!WorldPartitionActorFilter->ExportTextItem(ValueStr, DefaultValue, ParentObject, PortFlags, ExportRootScope))
287     Вызывает ValueStr.LeftInline(OriginalLen)
288     Возвращает false
292 Обновляет ValueStr операцией += с TEXT(")")
293 Возвращает true
```

<a id="sym-1362107"></a>

## FWorldPartitionActorFilter::ImportTextItem

Source/Runtime/Engine/Private/WorldPartition/Filter/WorldPartitionActorFilter.cpp, строка 296 · function

```
bool FWorldPartitionActorFilter::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * ParentObject,FOutputDevice * ErrorText)
```

AST · строки 296–393

```
298 Объявляет — FWorldPartitionActorFilter ImportedFilter;
299 Если (*Buffer != '(')
301   Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("FWorldPartitionActorFilter: Missing opening \'(\' while importing property values."))
304   Возвращает false
306 Операция — Buffer++
308 Цикл с условием — while (*Buffer != ')')
310   Объявляет — FSoftObjectPath AssetPath;
311   Если (!AssetPath.ImportTextItem(Buffer, PortFlags, ParentObject, ErrorText))
313     Возвращает false
316   Если (*Buffer != ';')
318     Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("FWorldPartitionActorFilter: Missing \';\' while importing property values."))
319     Возвращает false
321   Операция — Buffer++
322   Объявляет — bool bValue;
323   Если (*Buffer == '0' || *Buffer == '1')
325     Записывает в bValue значение *Buffer == '1'
327   Иначе
329     Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("FWorldPartitionActorFilter: Missing \'0\' or \'1\' while importing property values."))
330     Возвращает false
332   Операция — Buffer++
334   Если (*Buffer == ',')
336     Операция — Buffer++
338   Иначе
338     Если (*Buffer != ')')
340       Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("FWorldPartitionActorFilter: Missing \')\' while importing property values."))
341       Возвращает false
343   Записывает в ImportedFilter.DataLayerFilters.Add(AssetPath).bIncluded значение bValue
345 Операция — Buffer++
347 Если (*Buffer != '(')
349   Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("FWorldPartitionActorFilter: Missing opening \'(\' while importing property values."))
352   Возвращает false
354 Операция — Buffer++
356 Цикл с условием — while (*Buffer != ')')
358   Объявляет — FGuid ActorGuid;
359   Если (!ActorGuid.ImportTextItem(Buffer, PortFlags, ParentObject, ErrorText))
361     Возвращает false
364   Если (*Buffer != ';')
366     Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("FWorldPartitionActorFilter: Missing \';\' while importing property values."))
367     Возвращает false
369   Операция — Buffer++
371   Объявляет — FWorldPartitionActorFilter ChildFilter;
372   Если (!ChildFilter.ImportTextItem(Buffer, PortFlags, ParentObject, ErrorText))
374     Возвращает false
377   Если (*Buffer == ',')
379     Операция — Buffer++
381   Иначе
381     Если (*Buffer != ')')
383       Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("FWorldPartitionActorFilter: Missing \')\' while importing property values."))
384       Возвращает false
387   Вызывает ImportedFilter.AddChildFilter(ActorGuid, new FWorldPartitionActorFilter(MoveTemp(ChildFilter)))
389 Операция — Buffer++
391 Записывает в *this значение MoveTemp(ImportedFilter)
392 Возвращает true
```

<a id="sym-1362108"></a>

## AWorldPartitionCustomHLOD::AWorldPartitionCustomHLOD

Source/Runtime/Engine/Private/WorldPartition/HLOD/CustomHLODActor.cpp, строка 14 · function

```
AWorldPartitionCustomHLOD::AWorldPartitionCustomHLOD(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–20

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в StaticMeshComponent значение CreateDefaultSubobject<UStaticMeshComponent>(TEXT("RootComponent"))
18 Записывает в StaticMeshComponent->Mobility значение EComponentMobility::Static
19 Записывает в RootComponent значение StaticMeshComponent
```

<a id="sym-1362109"></a>

## AWorldPartitionCustomHLOD::GetUObject

Source/Runtime/Engine/Private/WorldPartition/HLOD/CustomHLODActor.cpp, строка 22 · function

```
UObject * AWorldPartitionCustomHLOD::GetUObject() const
```

AST · строки 22–25

```
24 Возвращает const_cast<AWorldPartitionCustomHLOD*>(this)
```

<a id="sym-1362110"></a>

## AWorldPartitionCustomHLOD::GetHLODLevel

Source/Runtime/Engine/Private/WorldPartition/HLOD/CustomHLODActor.cpp, строка 27 · function

```
ULevel * AWorldPartitionCustomHLOD::GetHLODLevel() const
```

Возвращает результат GetLevel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает GetLevel()
```

<a id="sym-1362111"></a>

## AWorldPartitionCustomHLOD::GetHLODNameOrLabel

Source/Runtime/Engine/Private/WorldPartition/HLOD/CustomHLODActor.cpp, строка 32 · function

```
FString AWorldPartitionCustomHLOD::GetHLODNameOrLabel() const
```

Возвращает результат GetActorNameOrLabel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает GetActorNameOrLabel()
```

<a id="sym-1362112"></a>

## AWorldPartitionCustomHLOD::DoesRequireWarmup

Source/Runtime/Engine/Private/WorldPartition/HLOD/CustomHLODActor.cpp, строка 37 · function

```
bool AWorldPartitionCustomHLOD::DoesRequireWarmup() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–40

```
39 Возвращает true
```

<a id="sym-1362113"></a>

## AWorldPartitionCustomHLOD::GetAssetsToWarmup

Source/Runtime/Engine/Private/WorldPartition/HLOD/CustomHLODActor.cpp, строка 42 · function

```
TSet<UObject * > AWorldPartitionCustomHLOD::GetAssetsToWarmup() const
```

AST · строки 42–63

```
44 Объявляет — TSet<UObject*> AssetsToWarmup;
46 Вызывает ForEachComponent<UStaticMeshComponent>(false, [&](UStaticMeshComponent* SMC) { for (int32 iMaterialIndex = 0; iMaterialIndex < SMC->GetNumMaterials(); ++iMaterialIndex) { if (UMaterialInterface* Material = SMC->GetMaterial(iMaterialIndex)) { AssetsToWarmup.Add(Material); } } if (UStaticMesh* StaticMesh = SMC->GetStaticMesh()) { AssetsToWarmup.Add(StaticMesh); } })
62 Возвращает AssetsToWarmup
```

<a id="sym-1362114"></a>

## AWorldPartitionCustomHLOD::GetAssetsToWarmup::__anon60f25fda0102

Source/Runtime/Engine/Private/WorldPartition/HLOD/CustomHLODActor.cpp, строка 47 · function

```
AWorldPartitionCustomHLOD::GetAssetsToWarmup::__anon60f25fda0102(UStaticMeshComponent* SMC)
```

Лямбда AST · строки 47–60

```
46 Захват лямбды — [&]
48 Цикл — for (int32 iMaterialIndex = 0; iMaterialIndex < SMC->GetNumMaterials(); ++iMaterialIndex)
50   Если (UMaterialInterface* Material = SMC->GetMaterial(iMaterialIndex))
52     Вызывает AssetsToWarmup.Add(Material)
56 Если (UStaticMesh* StaticMesh = SMC->GetStaticMesh())
58   Вызывает AssetsToWarmup.Add(StaticMesh)
```

<a id="sym-1362115"></a>

## AWorldPartitionCustomHLOD::SetVisibility

Source/Runtime/Engine/Private/WorldPartition/HLOD/CustomHLODActor.cpp, строка 65 · function

```
void AWorldPartitionCustomHLOD::SetVisibility(bool bInVisible)
```

AST · строки 65–74

```
67 Вызывает ForEachComponent<USceneComponent>(false, [bInVisible](USceneComponent* SceneComponent) { if (SceneComponent && (SceneComponent->GetVisibleFlag() != bInVisible)) { SceneComponent->SetVisibility(bInVisible, false); } })
```

<a id="sym-1362116"></a>

## AWorldPartitionCustomHLOD::SetVisibility::__anon60f25fda0202

Source/Runtime/Engine/Private/WorldPartition/HLOD/CustomHLODActor.cpp, строка 68 · function

```
AWorldPartitionCustomHLOD::SetVisibility::__anon60f25fda0202(USceneComponent* SceneComponent)
```

Лямбда AST · строки 68–73

```
67 Захват лямбды — [bInVisible]
69 Если (SceneComponent && (SceneComponent->GetVisibleFlag() != bInVisible))
71   Вызывает SceneComponent->SetVisibility(bInVisible, false)
```

<a id="sym-1362117"></a>

## AWorldPartitionCustomHLOD::GetSourceCellGuid

Source/Runtime/Engine/Private/WorldPartition/HLOD/CustomHLODActor.cpp, строка 76 · function

```
const FGuid & AWorldPartitionCustomHLOD::GetSourceCellGuid() const
```

Границы Ctags · строки 76–80

```
78 Объявляет — static const FGuid InvalidGuid;
79 Возвращает InvalidGuid
```

<a id="sym-1362118"></a>

## AWorldPartitionCustomHLOD::IsStandalone

Source/Runtime/Engine/Private/WorldPartition/HLOD/CustomHLODActor.cpp, строка 82 · function

```
bool AWorldPartitionCustomHLOD::IsStandalone() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–85

```
84 Возвращает false
```

<a id="sym-1362119"></a>

## AWorldPartitionCustomHLOD::GetStandaloneHLODGuid

Source/Runtime/Engine/Private/WorldPartition/HLOD/CustomHLODActor.cpp, строка 87 · function

```
const FGuid & AWorldPartitionCustomHLOD::GetStandaloneHLODGuid() const
```

Границы Ctags · строки 87–91

```
89 Объявляет — static const FGuid InvalidGuid;
90 Возвращает InvalidGuid
```

<a id="sym-1362120"></a>

## AWorldPartitionCustomHLOD::IsCustomHLOD

Source/Runtime/Engine/Private/WorldPartition/HLOD/CustomHLODActor.cpp, строка 93 · function

```
bool AWorldPartitionCustomHLOD::IsCustomHLOD() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–96

```
95 Возвращает true
```

<a id="sym-1362121"></a>

## AWorldPartitionCustomHLOD::GetCustomHLODGuid

Source/Runtime/Engine/Private/WorldPartition/HLOD/CustomHLODActor.cpp, строка 98 · function

```
const FGuid & AWorldPartitionCustomHLOD::GetCustomHLODGuid() const
```

Границы Ctags · строки 98–105

```
100 Ветка препроцессора — #if WITH_EDITOR
101   Возвращает GetActorInstanceGuid()
102   Ветка препроцессора — #else
103     Возвращает HLODInstanceGuid
```

<a id="sym-1362122"></a>

## AWorldPartitionCustomHLOD::BeginPlay

Source/Runtime/Engine/Private/WorldPartition/HLOD/CustomHLODActor.cpp, строка 107 · function

```
void AWorldPartitionCustomHLOD::BeginPlay()
```

AST · строки 107–111

```
109 Вызывает Super::BeginPlay()
110 Вызывает GetWorld()->GetSubsystem<UWorldPartitionHLODRuntimeSubsystem>()->RegisterHLODObject(this)
```

<a id="sym-1362123"></a>

## AWorldPartitionCustomHLOD::EndPlay

Source/Runtime/Engine/Private/WorldPartition/HLOD/CustomHLODActor.cpp, строка 113 · function

```
void AWorldPartitionCustomHLOD::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 113–117

```
115 Вызывает GetWorld()->GetSubsystem<UWorldPartitionHLODRuntimeSubsystem>()->UnregisterHLODObject(this)
116 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-1362124"></a>

## AWorldPartitionCustomHLOD::PreSave

Source/Runtime/Engine/Private/WorldPartition/HLOD/CustomHLODActor.cpp, строка 120 · function

```
void AWorldPartitionCustomHLOD::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 120–130

```
122 Вызывает Super::PreSave(ObjectSaveContext)
124 Если (ObjectSaveContext.IsCooking())
126   Записывает в HLODInstanceGuid значение GetActorInstanceGuid()
129 Вызывает SetActorEnableCollision(false)
```

<a id="sym-1362125"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHLODDestruction,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1362126"></a>

## UWorldPartitionDestructibleHLODComponent::UWorldPartitionDestructibleHLODComponent

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 18 · function

```
UWorldPartitionDestructibleHLODComponent::UWorldPartitionDestructibleHLODComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–23

```
19 Инициализирует — : Super(ObjectInitializer) , VisibilityTextureSize(0)
22 Вызывает SetIsReplicatedByDefault(true)
```

<a id="sym-1362127"></a>

## UWorldPartitionDestructibleHLODComponent::GetDestructibleActors

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 25 · function

```
const TArray<FName> & UWorldPartitionDestructibleHLODComponent::GetDestructibleActors() const
```

Границы Ctags · строки 25–28

```
27 Возвращает DestructibleActors
```

<a id="sym-1362128"></a>

## FWorldPartitionDestructibleHLODState::Initialize

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 30 · function

```
void FWorldPartitionDestructibleHLODState::Initialize(UWorldPartitionDestructibleHLODComponent * InDestructibleHLODComponent)
```

AST · строки 30–63

```
32 Записывает в OwnerComponent значение InDestructibleHLODComponent
34 Записывает в NumDestructibleActors значение InDestructibleHLODComponent->GetDestructibleActors().Num()
36 Объявляет — const ENetMode NetMode = OwnerComponent->GetNetMode();
37 Записывает в bIsClient значение NetMode != ENetMode::NM_DedicatedServer
38 Записывает в bIsServer значение NetMode == ENetMode::NM_DedicatedServer || NetMode == ENetMode::NM_ListenServer
40 Если (bIsServer)
42   Вызывает DamagedActors.Reserve(NumDestructibleActors)
43   Вызывает ActorsToDamagedActorsMapping.SetNum(NumDestructibleActors)
44   Перебор — for (auto& Entry : ActorsToDamagedActorsMapping)
46     Записывает в Entry значение INDEX_NONE
50 Если (bIsClient)
53   Если (!DamagedActors.IsEmpty())
55     Цикл — for (int32 DamagedActorIndex = 0; DamagedActorIndex < DamagedActors.Num(); ++DamagedActorIndex)
57       Вызывает ApplyDamagedActorState(DamagedActorIndex)
60     Вызывает OwnerComponent->OnDestructionStateUpdated()
```

<a id="sym-1362129"></a>

## FWorldPartitionDestructibleHLODState::SetActorHealth

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 65 · function

```
void FWorldPartitionDestructibleHLODState::SetActorHealth(int32 InActorIndex,uint8 InActorHealth)
```

AST · строки 65–111

```
67 Если (InActorIndex < 0 || InActorIndex >= NumDestructibleActors)
69   Вызывает UE_LOGF(LogHLODDestruction, Error, "Invalid actor index provided to SetActorHealth() (%d, max = %d)", InActorIndex, NumDestructibleActors)
70   Завершает вызов без значения
74 Если (IsServer())
77   Объявляет — bool bReplicationNeeded = false;
78   Объявляет — auto ReplicationNeeded = [this, &bReplicationNeeded]() { if (!bReplicationNeeded) { OwnerComponent->GetOwner()->FlushNetDormancy(); bReplicationNeeded = true; } };
87   Объявляет — int32 DamagedActorIdx = ActorsToDamagedActorsMapping[InActorIndex];
90   Если (DamagedActorIdx == INDEX_NONE)
92     Вызывает ReplicationNeeded()
93     Записывает в DamagedActorIdx значение DamagedActors.Num()
94     Записывает в ActorsToDamagedActorsMapping[InActorIndex] значение DamagedActorIdx
95     Вызывает DamagedActors.Emplace(InActorIndex)
98   Объявляет — FWorldPartitionDestructibleHLODDamagedActorState& DamagedActor = DamagedActors[DamagedActorIdx];
99   Вызывает check(DamagedActor.ActorIndex == InActorIndex)
100   Если (DamagedActor.ActorHealth != InActorHealth)
102     Вызывает ReplicationNeeded()
103     Записывает в DamagedActor.ActorHealth значение InActorHealth
106   Если (bReplicationNeeded)
108     Вызывает MarkItemDirty(DamagedActor)
```

<a id="sym-1362130"></a>

## FWorldPartitionDestructibleHLODState::SetActorHealth::__anonfa8c82030102

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 79 · function

```
FWorldPartitionDestructibleHLODState::SetActorHealth::__anonfa8c82030102()
```

Лямбда AST · строки 79–85

```
78 Захват лямбды — [this, &bReplicationNeeded]
80 Если (!bReplicationNeeded)
82   Вызывает OwnerComponent->GetOwner()->FlushNetDormancy()
83   Записывает в bReplicationNeeded значение true
```

<a id="sym-1362131"></a>

## FWorldPartitionDestructibleHLODState::PostReplicatedAdd

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 113 · function

```
void FWorldPartitionDestructibleHLODState::PostReplicatedAdd(const TArrayView<int32> & AddedIndices,int32 FinalSize)
```

Передаёт управление PostReplicatedChange с аргументами AddedIndices, FinalSize. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает PostReplicatedChange(AddedIndices, FinalSize)
```

<a id="sym-1362132"></a>

## FWorldPartitionDestructibleHLODState::PostReplicatedChange

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 118 · function

```
void FWorldPartitionDestructibleHLODState::PostReplicatedChange(const TArrayView<int32> & ChangedIndices,int32 FinalSize)
```

AST · строки 118–134

```
123 Если (OwnerComponent)
125   Вызывает check(IsClient())
127   Перебор — for (int32 ChangedIndex : ChangedIndices)
129     Вызывает ApplyDamagedActorState(ChangedIndex)
132   Вызывает OwnerComponent->OnDestructionStateUpdated()
```

<a id="sym-1362133"></a>

## FWorldPartitionDestructibleHLODState::ApplyDamagedActorState

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 136 · function

```
void FWorldPartitionDestructibleHLODState::ApplyDamagedActorState(int32 DamagedActorIndex)
```

AST · строки 136–147

```
138 Если (DamagedActors.IsValidIndex(DamagedActorIndex))
140   Объявляет — const FWorldPartitionDestructibleHLODDamagedActorState& DamagedActorState = DamagedActors[DamagedActorIndex];
141   Вызывает OwnerComponent->ApplyDamagedActorState(DamagedActorState.ActorIndex, DamagedActorState.ActorHealth)
143 Иначе
145   Вызывает UE_LOGF(LogHLODDestruction, Error, "Invalid damaged actor index %d (num = %d)", DamagedActorIndex, DamagedActors.Num())
```

<a id="sym-1362134"></a>

## UWorldPartitionDestructibleHLODComponent::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 149 · function

```
void UWorldPartitionDestructibleHLODComponent::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 149–158

```
151 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
154 Объявляет — FDoRepLifetimeParams Params;
155 Записывает в Params.bIsPushBased значение true
157 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UWorldPartitionDestructibleHLODComponent, DestructibleHLODState, Params)
```

<a id="sym-1362135"></a>

## UWorldPartitionDestructibleHLODComponent::BeginPlay

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 160 · function

```
void UWorldPartitionDestructibleHLODComponent::BeginPlay()
```

AST · строки 160–172

```
162 Вызывает Super::BeginPlay()
164 Объявляет — const bool bIsClient = GetNetMode() != ENetMode::NM_DedicatedServer;
165 Если (bIsClient)
167   Вызывает VisibilityBuffer.SetNumUninitialized(FMath::RoundUpToPowerOfTwo(GetDestructibleActors().Num()))
168   Вызывает FMemory::Memset(VisibilityBuffer.GetData(), FWorldPartitionDestructibleHLODDamagedActorState::MAX_HEALTH, VisibilityBuffer.Num())
171 Вызывает DestructibleHLODState.Initialize(this)
```

<a id="sym-1362136"></a>

## UWorldPartitionDestructibleHLODComponent::OnDestructionStateUpdated

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 174 · function

```
void UWorldPartitionDestructibleHLODComponent::OnDestructionStateUpdated()
```

Передаёт управление UpdateVisibilityTexture без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает UpdateVisibilityTexture()
```

<a id="sym-1362137"></a>

## UWorldPartitionDestructibleHLODComponent::DestroyActor

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 179 · function

```
void UWorldPartitionDestructibleHLODComponent::DestroyActor(int32 ActorIndex)
```

Передаёт управление DamageActor с аргументами ActorIndex, 0.0f. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает DamageActor(ActorIndex, 0.0f)
```

<a id="sym-1362138"></a>

## UWorldPartitionDestructibleHLODComponent::DamageActor

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 184 · function

```
void UWorldPartitionDestructibleHLODComponent::DamageActor(int32 ActorIndex,float RemainingHealthPercent)
```

AST · строки 184–198

```
187 Объявляет — const uint8 ActorHealth = FMath::Clamp(RemainingHealthPercent, 0, 1) * FWorldPartitionDestructibleHLODDamagedActorState::MAX_HEALTH;
189 Вызывает DestructibleHLODState.SetActorHealth(ActorIndex, ActorHealth)
192 Объявляет — const bool bIsClient = GetNetMode() != ENetMode::NM_DedicatedServer;
193 Если (bIsClient && FApp::CanEverRender())
195   Вызывает ApplyDamagedActorState(ActorIndex, ActorHealth)
196   Вызывает OnDestructionStateUpdated()
```

<a id="sym-1362139"></a>

## UWorldPartitionDestructibleHLODComponent::ApplyDamagedActorState

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 200 · function

```
void UWorldPartitionDestructibleHLODComponent::ApplyDamagedActorState(int32 ActorIndex,const uint8 ActorHealth)
```

AST · строки 200–221

```
202 Если (VisibilityBuffer.IsValidIndex(ActorIndex))
204   Записывает в VisibilityBuffer[ActorIndex] значение ActorHealth
207 Если (ActorHealth == 0)
209   Объявляет — static const FTransform ZeroedTransform = FTransform::Identity.GetScaled(0);
212   Вызывает DestructibleHLODInstancesMappingData.ForEachActorInstancingMapping(ActorIndex, [](UHLODInstancedStaticMeshComponent* HLODComponent, uint32 InstancesStart, uint32 InstancesCount) { // Clear all instances associated with the actor if (ensure(IsValid(HLODComponent))) { HLODComponent->BatchUpdateInstancesTransform(InstancesStart, InstancesCount, ZeroedTransform, false, true, false); } })
```

<a id="sym-1362140"></a>

## UWorldPartitionDestructibleHLODComponent::ApplyDamagedActorState::__anonfa8c82030202

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 213 · function

```
UWorldPartitionDestructibleHLODComponent::ApplyDamagedActorState::__anonfa8c82030202(UHLODInstancedStaticMeshComponent* HLODComponent, uint32 InstancesStart, uint32 InstancesCount)
```

Лямбда AST · строки 213–219

```
212 Захват лямбды — []
215 Если (ensure(IsValid(HLODComponent)))
217   Вызывает HLODComponent->BatchUpdateInstancesTransform(InstancesStart, InstancesCount, ZeroedTransform, false, true, false)
```

<a id="sym-1362141"></a>

## UWorldPartitionDestructibleHLODComponent::SetupVisibilityTexture

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 223 · function

```
void UWorldPartitionDestructibleHLODComponent::SetupVisibilityTexture()
```

AST · строки 223–271

```
225 Если (!VisibilityTexture && DestructibleHLODMaterial)
228   Объявляет — float NumberOfInstances = 0.0f;
229   Если (DestructibleHLODMaterial->GetScalarParameterValue(FMaterialParameterInfo("NumInstances"), NumberOfInstances, true))
232     Объявляет — uint32 TextureSize = FMath::TruncToInt(NumberOfInstances);
234     Объявляет — FTexture2DDynamicCreateInfo CreateInfo;
235     Записывает в CreateInfo.Format значение PF_G8
236     Записывает в CreateInfo.Filter значение TF_Nearest
237     Записывает в CreateInfo.SamplerAddressMode значение AM_Clamp
238     Записывает в CreateInfo.bSRGB значение false
240     Объявляет — UTexture2DDynamic* DynamicInstanceTexture = UTexture2DDynamic::Create(TextureSize, 1, CreateInfo);
241     Если (DynamicInstanceTexture)
243       Записывает в VisibilityTexture значение DynamicInstanceTexture
244       Записывает в VisibilityTextureSize значение TextureSize
247     Если (VisibilityTexture)
250       Объявляет — UMaterialInstanceDynamic* MaterialInstance = UMaterialInstanceDynamic::Create(DestructibleHLODMaterial, this);
251       Вызывает MaterialInstance->SetTextureParameterValue("InstanceVisibilityTexture", VisibilityTexture)
252       Записывает в VisibilityMaterial значение MaterialInstance
255     Если (VisibilityMaterial)
258       Вызывает GetOwner()->ForEachComponent<UStaticMeshComponent>(false, [this](UStaticMeshComponent* SMComponent) { if (UMaterialInterface* Material = SMComponent->GetMaterial(0)) { if (Material == DestructibleHLODMaterial) { SMComponent->SetMaterial(0, VisibilityMaterial); } } })
```

<a id="sym-1362142"></a>

## UWorldPartitionDestructibleHLODComponent::SetupVisibilityTexture::__anonfa8c82030302

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 259 · function

```
UWorldPartitionDestructibleHLODComponent::SetupVisibilityTexture::__anonfa8c82030302(UStaticMeshComponent* SMComponent)
```

Лямбда AST · строки 259–267

```
258 Захват лямбды — [this]
260 Если (UMaterialInterface* Material = SMComponent->GetMaterial(0))
262   Если (Material == DestructibleHLODMaterial)
264     Вызывает SMComponent->SetMaterial(0, VisibilityMaterial)
```

<a id="sym-1362143"></a>

## UWorldPartitionDestructibleHLODComponent::UpdateVisibilityTexture

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 273 · function

```
void UWorldPartitionDestructibleHLODComponent::UpdateVisibilityTexture()
```

AST · строки 273–304

```
275 Если (!DestructibleHLODState.IsClient() || !FApp::CanEverRender())
277   Завершает вызов без значения
280 Вызывает SetupVisibilityTexture()
282 Если (VisibilityTexture)
284   Объявляет — FTexture2DDynamicResource* TextureResource = static_cast<FTexture2DDynamicResource*>(VisibilityTexture->GetResource());
286   Если (FApp::CanEverRender() && ensure(TextureResource))
288     Вызывает ENQUEUE_RENDER_COMMAND(FUpdateHLODVisibilityTexture)( [TextureResource, VisibilityTextureSize = VisibilityTextureSize, VisibilityBuffer = VisibilityBuffer](FRHICommandListImmediate& RHICmdList) { FRHITexture* TextureRHI = TextureResource->GetTexture2DRHI(); FRHILockTextureArgs LockArgs = FRHILockTextureArgs::Lock2D(TextureRHI, 0, RLM_WriteOnly, false, false); FRHILockTextureResult LockResult = RHICmdList.LockTexture(LockArgs); { checkf(VisibilityTextureSize <= LockResult.Stride, TEXT("UpdateVisibilityTexture: copy dest (%d) is smaller than source (%d)"), LockResult.Stride, VisibilityTextureSize); checkf(VisibilityTextureSize <= (uint32)VisibilityBuffer.Num(), TEXT("UpdateVisibilityTexture: Visibility texture size (%d) is greater than the visibility buffer size (%d)"), VisibilityTextureSize, VisibilityBuffer.Num()); uint32 CopyLen = FMath::Min(VisibilityTextureSize, FMath::Min(LockResult.Stride, (uint32)VisibilityBuffer.Num())); FMemory::Memcpy((uint8*)LockResult.Data, VisibilityBuffer.GetData(), CopyLen); } RHICmdList.UnlockTexture(LockArgs); })
```

<a id="sym-1362144"></a>

## UWorldPartitionDestructibleHLODComponent::UpdateVisibilityTexture::__anonfa8c82030402

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 290 · function

```
UWorldPartitionDestructibleHLODComponent::UpdateVisibilityTexture::__anonfa8c82030402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 290–301

```
289 Захват лямбды — [TextureResource, VisibilityTextureSize = VisibilityTextureSize, VisibilityBuffer = VisibilityBuffer]
291 Объявляет — FRHITexture* TextureRHI = TextureResource->GetTexture2DRHI();
292 Объявляет — FRHILockTextureArgs LockArgs = FRHILockTextureArgs::Lock2D(TextureRHI, 0, RLM_WriteOnly, false, false);
293 Объявляет — FRHILockTextureResult LockResult = RHICmdList.LockTexture(LockArgs);
295 Вызывает checkf(VisibilityTextureSize <= LockResult.Stride, TEXT("UpdateVisibilityTexture: copy dest (%d) is smaller than source (%d)"), LockResult.Stride, VisibilityTextureSize)
296 Вызывает checkf(VisibilityTextureSize <= (uint32)VisibilityBuffer.Num(), TEXT("UpdateVisibilityTexture: Visibility texture size (%d) is greater than the visibility buffer size (%d)"), VisibilityTextureSize, VisibilityBuffer.Num())
297 Объявляет — uint32 CopyLen = FMath::Min(VisibilityTextureSize, FMath::Min(LockResult.Stride, (uint32)VisibilityBuffer.Num()));
298 Вызывает FMemory::Memcpy((uint8*)LockResult.Data, VisibilityBuffer.GetData(), CopyLen)
300 Вызывает RHICmdList.UnlockTexture(LockArgs)
```

<a id="sym-1362145"></a>

## UWorldPartitionDestructibleHLODComponent::SetDestructibleActors

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 307 · function

```
void UWorldPartitionDestructibleHLODComponent::SetDestructibleActors(const TArray<FName> & InDestructibleActors)
```

Выполняет присваивание DestructibleActors из InDestructibleActors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 307–310

```
309 Записывает в DestructibleActors значение InDestructibleActors
```

<a id="sym-1362146"></a>

## UWorldPartitionDestructibleHLODComponent::SetDestructibleHLODMaterial

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 312 · function

```
void UWorldPartitionDestructibleHLODComponent::SetDestructibleHLODMaterial(UMaterialInterface * InDestructibleMaterial)
```

Выполняет присваивание DestructibleHLODMaterial из InDestructibleMaterial. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 312–315

```
314 Записывает в DestructibleHLODMaterial значение InDestructibleMaterial
```

<a id="sym-1362147"></a>

## UWorldPartitionDestructibleHLODComponent::SetHLODInstancingPackedMappingData

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 317 · function

```
void UWorldPartitionDestructibleHLODComponent::SetHLODInstancingPackedMappingData(FHLODInstancingPackedMappingData && InHLODInstancingPackedMappingData)
```

AST · строки 317–320

```
319 Записывает в DestructibleHLODInstancesMappingData значение MoveTemp(InHLODInstancingPackedMappingData)
```

<a id="sym-1362148"></a>

## UDEPRECATED_UWorldPartitionDestructibleHLODMeshComponent::UDEPRECATED_UWorldPartitionDestructibleHLODMeshComponent

Source/Runtime/Engine/Private/WorldPartition/HLOD/DestructibleHLODComponent.cpp, строка 323 · function

```
UDEPRECATED_UWorldPartitionDestructibleHLODMeshComponent::UDEPRECATED_UWorldPartitionDestructibleHLODMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 323–326

```
324 Инициализирует — : Super(ObjectInitializer)
325 Пустое тело функции.
```

<a id="sym-1362149"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 46 · prototype

```
DEFINE_LOG_CATEGORY(LogHLODHash)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1362150"></a>

## AWorldPartitionHLOD::AWorldPartitionHLOD

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 62 · function

```
AWorldPartitionHLOD::AWorldPartitionHLOD(const FObjectInitializer & ObjectInitializer)
```

AST · строки 62–87

```
63 Инициализирует — : Super(ObjectInitializer) , bRequireWarmup(false)
66 Вызывает SetCanBeDamaged(false)
67 Вызывает SetActorEnableCollision(false)
72 Записывает в bReplicates значение true
74 Записывает в NetDormancy значение DORM_Initial
75 Вызывает SetNetUpdateFrequency(1.f)
77 Ветка препроцессора — #if WITH_EDITORONLY_DATA
78   Записывает в HLODBounds значение FBox(EForceInit::ForceInit)
81 Ветка препроцессора — #if WITH_EDITOR
82   Если (!IsInAsyncLoadingThread())
84     Вызывает FWorldDelegates::OnWorldCleanup.AddUObject(this, &AWorldPartitionHLOD::OnWorldCleanup)
```

<a id="sym-1362151"></a>

## AWorldPartitionHLOD::GetHLODLevel

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 89 · function

```
ULevel * AWorldPartitionHLOD::GetHLODLevel() const
```

Возвращает результат GetLevel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает GetLevel()
```

<a id="sym-1362152"></a>

## AWorldPartitionHLOD::GetHLODNameOrLabel

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 94 · function

```
FString AWorldPartitionHLOD::GetHLODNameOrLabel() const
```

Возвращает результат GetActorNameOrLabel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает GetActorNameOrLabel()
```

<a id="sym-1362153"></a>

## AWorldPartitionHLOD::GetSourceCellGuid

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 99 · function

```
const FGuid & AWorldPartitionHLOD::GetSourceCellGuid() const
```

Границы Ctags · строки 99–112

```
103 Если (!SourceCellGuid.IsValid())
105   Объявляет — const UWorldPartitionRuntimeCell* Cell = Cast<UWorldPartitionRuntimeCell>(GetLevel()->GetWorldPartitionRuntimeCell());
106   Если (Cell && Cell->GetIsHLOD())
108     Записывает в const_cast<AWorldPartitionHLOD*>(this)->SourceCellGuid значение Cell->GetSourceCellGuid()
111 Возвращает SourceCellGuid
```

<a id="sym-1362154"></a>

## AWorldPartitionHLOD::IsStandalone

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 114 · function

```
bool AWorldPartitionHLOD::IsStandalone() const
```

Возвращает результат StandaloneHLODGuid.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает StandaloneHLODGuid.IsValid()
```

<a id="sym-1362155"></a>

## AWorldPartitionHLOD::GetStandaloneHLODGuid

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 119 · function

```
const FGuid & AWorldPartitionHLOD::GetStandaloneHLODGuid() const
```

Границы Ctags · строки 119–128

```
121 Ветка препроцессора — #if WITH_EDITOR
122   Если (IsStandalone())
124     Возвращает GetActorInstanceGuid()
127 Возвращает StandaloneHLODGuid
```

<a id="sym-1362156"></a>

## AWorldPartitionHLOD::IsCustomHLOD

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 130 · function

```
bool AWorldPartitionHLOD::IsCustomHLOD() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 130–133

```
132 Возвращает false
```

<a id="sym-1362157"></a>

## AWorldPartitionHLOD::GetCustomHLODGuid

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 135 · function

```
const FGuid & AWorldPartitionHLOD::GetCustomHLODGuid() const
```

Границы Ctags · строки 135–139

```
137 Объявляет — static const FGuid InvalidGuid;
138 Возвращает InvalidGuid
```

<a id="sym-1362158"></a>

## AWorldPartitionHLOD::SetVisibility

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 141 · function

```
void AWorldPartitionHLOD::SetVisibility(bool bInVisible)
```

AST · строки 141–150

```
143 Вызывает ForEachComponent<USceneComponent>(false, [bInVisible](USceneComponent* SceneComponent) { if (SceneComponent && (SceneComponent->GetVisibleFlag() != bInVisible)) { SceneComponent->SetVisibility(bInVisible, false); } })
```

<a id="sym-1362159"></a>

## AWorldPartitionHLOD::SetVisibility::__anon15b7709f0102

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 144 · function

```
AWorldPartitionHLOD::SetVisibility::__anon15b7709f0102(USceneComponent* SceneComponent)
```

Лямбда AST · строки 144–149

```
143 Захват лямбды — [bInVisible]
145 Если (SceneComponent && (SceneComponent->GetVisibleFlag() != bInVisible))
147   Вызывает SceneComponent->SetVisibility(bInVisible, false)
```

<a id="sym-1362160"></a>

## AWorldPartitionHLOD::GetAssetsToWarmup

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 152 · function

```
TSet<UObject * > AWorldPartitionHLOD::GetAssetsToWarmup() const
```

AST · строки 152–179

```
154 Объявляет — TSet<UObject*> AssetsToWarmup;
156 Вызывает ForEachComponent<UStaticMeshComponent>(false, [&](UStaticMeshComponent* SMC) { // Assume ISM HLOD don't need warmup, as they are actually found in the source level if (SMC->IsA<UInstancedStaticMeshComponent>()) { return; } for (int32 iMaterialIndex = 0; iMaterialIndex < SMC->GetNumMaterials(); ++iMaterialIndex) { if (UMaterialInterface* Material = SMC->GetMaterial(iMaterialIndex)) { AssetsToWarmup.Add(Material); } } if (UStaticMesh* StaticMesh = SMC->GetStaticMesh()) { AssetsToWarmup.Add(StaticMesh); } })
178 Возвращает AssetsToWarmup
```

<a id="sym-1362161"></a>

## AWorldPartitionHLOD::GetAssetsToWarmup::__anon15b7709f0202

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 157 · function

```
AWorldPartitionHLOD::GetAssetsToWarmup::__anon15b7709f0202(UStaticMeshComponent* SMC)
```

Лямбда AST · строки 157–176

```
156 Захват лямбды — [&]
159 Если (SMC->IsA<UInstancedStaticMeshComponent>())
161   Завершает вызов без значения
164 Цикл — for (int32 iMaterialIndex = 0; iMaterialIndex < SMC->GetNumMaterials(); ++iMaterialIndex)
166   Если (UMaterialInterface* Material = SMC->GetMaterial(iMaterialIndex))
168     Вызывает AssetsToWarmup.Add(Material)
172 Если (UStaticMesh* StaticMesh = SMC->GetStaticMesh())
174   Вызывает AssetsToWarmup.Add(StaticMesh)
```

<a id="sym-1362162"></a>

## AWorldPartitionHLOD::BeginPlay

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 181 · function

```
void AWorldPartitionHLOD::BeginPlay()
```

AST · строки 181–185

```
183 Вызывает Super::BeginPlay()
184 Вызывает GetWorld()->GetSubsystem<UWorldPartitionHLODRuntimeSubsystem>()->RegisterHLODObject(this)
```

<a id="sym-1362163"></a>

## AWorldPartitionHLOD::EndPlay

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 187 · function

```
void AWorldPartitionHLOD::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 187–191

```
189 Вызывает GetWorld()->GetSubsystem<UWorldPartitionHLODRuntimeSubsystem>()->UnregisterHLODObject(this)
190 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-1362164"></a>

## AWorldPartitionHLOD::Serialize

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 193 · function

```
void AWorldPartitionHLOD::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 193–232

```
195 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
196 Вызывает Ar.UsingCustomVersion(FUE5SpecialProjectStreamObjectVersion::GUID)
197 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
198 Вызывает Ar.UsingCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID)
200 Вызывает Super::Serialize(Ar)
202 Ветка препроцессора — #if WITH_EDITOR
203   Если (Ar.IsLoading())
205     Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::WorldPartitionStreamingCellsNamingShortened)
207       Записывает в SourceCell_DEPRECATED значение SourceCell_DEPRECATED.ToString().Replace(TEXT("WPRT_"), TEXT(""), ESearchCase::CaseSensitive).Replace(TEXT("Cell_"), TEXT(""), ESearchCase::CaseSensitive)
210     Если (Ar.CustomVer(FUE5SpecialProjectStreamObjectVersion::GUID) < FUE5SpecialProjectStreamObjectVersion::ConvertWorldPartitionHLODsCellsToName)
212       Объявляет — FString CellName;
213       Объявляет — FString CellContext;
214       Объявляет — const FString CellPath = FPackageName::GetShortName(SourceCell_DEPRECATED.ToSoftObjectPath().GetSubPathString());
215       Если (!CellPath.Split(TEXT("."), &CellContext, &CellName, ESearchCase::CaseSensitive, ESearchDir::FromEnd))
217         Записывает в CellName значение CellPath
219       Записывает в SourceCellName_DEPRECATED значение *CellName
222     Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WorldPartitionHLODSourceActorsRefactor)
224       Вызывает check(!SourceActors)
225       Объявляет — UWorldPartitionHLODSourceActorsFromCell* SourceActorsFromCell = NewObject<UWorldPartitionHLODSourceActorsFromCell>(this);
226       Вызывает SourceActorsFromCell->SetActors(MoveTemp(HLODSubActors_DEPRECATED))
227       Вызывает SourceActorsFromCell->SetHLODLayer(SubActorsHLODLayer_DEPRECATED)
228       Записывает в SourceActors значение SourceActorsFromCell
```

<a id="sym-1362165"></a>

## AWorldPartitionHLOD::IsEditorOnly

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 234 · function

```
bool AWorldPartitionHLOD::IsEditorOnly() const
```

AST · строки 234–243

```
237 Если (!IsTemplate() && GetRootComponent() == nullptr)
239   Возвращает true
242 Возвращает Super::IsEditorOnly()
```

<a id="sym-1362166"></a>

## AWorldPartitionHLOD::NeedsLoadForServer

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 245 · function

```
bool AWorldPartitionHLOD::NeedsLoadForServer() const
```

Возвращает результат GetIsReplicated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–249

```
248 Возвращает GetIsReplicated()
```

<a id="sym-1362167"></a>

## AWorldPartitionHLOD::PostLoad

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 251 · function

```
void AWorldPartitionHLOD::PostLoad()
```

AST · строки 251–340

```
253 Вызывает Super::PostLoad()
255 Ветка препроцессора — #if WITH_EDITOR
256   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WorldPartitionStreamingCellsNamingShortened)
258     Если (!HLODSubActors_DEPRECATED.IsEmpty())
262       Объявляет — FName ExternalActorsPath = HLODSubActors_DEPRECATED[0].ContainerPackage;
263       Объявляет — FString WorldName = FPackageName::GetShortName(ExternalActorsPath);
266       Объявляет — FString CellName = SourceCellName_DEPRECATED.ToString();
267       Объявляет — bool bRemoved = CellName.RemoveFromStart(WorldName + TEXT("_"), ESearchCase::CaseSensitive);
268       Если (bRemoved)
270         Записывает в SourceCellName_DEPRECATED значение *CellName
275   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WorldPartitionHLODActorUseSourceCellGuid)
277     Вызывает check(!SourceCellName_DEPRECATED.IsNone())
278     Вызывает check(!SourceCellGuid.IsValid())
280     Объявляет — FString GridName;
281     Объявляет — int64 CellGlobalCoord[3];
282     Объявляет — uint32 DataLayerID;
283     Объявляет — uint32 ContentBundleID;
286     Объявляет — TArray<FString> Tokens;
287     Если (SourceCellName_DEPRECATED.ToString().ParseIntoArray(Tokens, TEXT("_")) >= 4)
289       Объявляет — int32 CurrentIndex = 0;
290       Записывает в GridName значение Tokens[CurrentIndex++]
293       Цикл с условием — while(Tokens.IsValidIndex(CurrentIndex))
295         Если ((Tokens[CurrentIndex][0] == TEXT('L')) && (Tokens[CurrentIndex].Len() > 1))
297           Если (FCString::IsNumeric(*Tokens[CurrentIndex] + 1))
299             Выходит из ближайшего цикла или switch — break;
303         Обновляет GridName операцией += с TEXT("_")
304         Обновляет GridName операцией += с Tokens[CurrentIndex++]
307       Записывает в GridName значение GridName.ToLower()
309       Записывает в CellGlobalCoord[2] значение Tokens.IsValidIndex(CurrentIndex) ? FCString::Strtoui64(*Tokens[CurrentIndex++] + 1, nullptr, 10) : 0
310       Записывает в CellGlobalCoord[0] значение Tokens.IsValidIndex(CurrentIndex) ? FCString::Strtoui64(*Tokens[CurrentIndex++] + 1, nullptr, 10) : 0
311       Записывает в CellGlobalCoord[1] значение Tokens.IsValidIndex(CurrentIndex) ? FCString::Strtoui64(*Tokens[CurrentIndex++] + 1, nullptr, 10) : 0
312       Записывает в DataLayerID значение Tokens.IsValidIndex(CurrentIndex) ? FCString::Strtoui64(*Tokens[CurrentIndex++] + 2, nullptr, 16) : 0
313       Записывает в ContentBundleID значение Tokens.IsValidIndex(CurrentIndex) ? FCString::Strtoui64(*Tokens[CurrentIndex++] + 2, nullptr, 16) : 0
316     Объявляет — FArchiveMD5 ArMD5;
317     Операция — ArMD5 << GridName << CellGlobalCoord[0] << CellGlobalCoord[1] << CellGlobalCoord[2] << DataLayerID << ContentBundleID
319     Записывает в SourceCellGuid значение ArMD5.GetGuidFromHash()
320     Вызывает check(SourceCellGuid.IsValid())
324   Если (GetLinkerCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID) < FFortniteReleaseBranchCustomObjectVersion::WorldPartitionRuntimeCellGuidWithCellSize)
326     Если (SourceCellGuid.IsValid())
328       Объявляет — int32 CellSize = (int32)FMath::RoundToInt(HLODBounds.GetSize().X);
330       Объявляет — FArchiveMD5 ArMD5;
331       Операция — ArMD5 << SourceCellGuid << CellSize
333       Записывает в SourceCellGuid значение ArMD5.GetGuidFromHash()
334       Вызывает check(SourceCellGuid.IsValid())
338   Вызывает FWorldDelegates::OnWorldCleanup.AddUObject(this, &AWorldPartitionHLOD::OnWorldCleanup)
```

<a id="sym-1362168"></a>

## AWorldPartitionHLOD::PreSave

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 343 · function

```
void AWorldPartitionHLOD::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 343–381

```
345 Вызывает Super::PreSave(ObjectSaveContext)
347 Если (ObjectSaveContext.IsFromAutoSave())
349   Завершает вызов без значения
353 Вызывает SetActorEnableCollision(false)
355 Вызывает ForEachComponent<UPrimitiveComponent>(false, [this, &ObjectSaveContext](UPrimitiveComponent* PrimitiveComponent) { // Disable collision on HLOD components PrimitiveComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision); // When cooking, get rid of collision data if (ObjectSaveContext.IsCooking()) { if (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(PrimitiveComponent)) { if (UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh()) { // If the HLOD process did create this static mesh if (StaticMesh->GetPackage() == GetPackage()) { UE::Private::HLOD::RemoveCollisionData(StaticMesh); } } } } })
377 Если (ObjectSaveContext.IsCooking() && IsStandalone())
379   Записывает в StandaloneHLODGuid значение GetActorInstanceGuid()
```

<a id="sym-1362169"></a>

## AWorldPartitionHLOD::PreSave::__anon15b7709f0302

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 356 · function

```
AWorldPartitionHLOD::PreSave::__anon15b7709f0302(UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 356–375

```
355 Захват лямбды — [this, &ObjectSaveContext]
358 Вызывает PrimitiveComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
361 Если (ObjectSaveContext.IsCooking())
363   Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(PrimitiveComponent))
365     Если (UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh())
368       Если (StaticMesh->GetPackage() == GetPackage())
370         Вызывает UE::Private::HLOD::RemoveCollisionData(StaticMesh)
```

<a id="sym-1362170"></a>

## AWorldPartitionHLOD::PostInitProperties

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 384 · function

```
void AWorldPartitionHLOD::PostInitProperties()
```

AST · строки 384–393

```
386 Вызывает Super::PostInitProperties()
388 Если (HasAnyFlags(RF_ClassDefaultObject) && ExactCast<AWorldPartitionHLOD>(this))
390   Вызывает CVarWorldPartitionHLODForceDisableShadows->OnChangedDelegate().RemoveAll(this)
391   Вызывает CVarWorldPartitionHLODForceDisableShadows->OnChangedDelegate().AddUObject(this, &AWorldPartitionHLOD::OnForceDisableShadowsCVarChanged)
```

<a id="sym-1362171"></a>

## AWorldPartitionHLOD::BeginDestroy

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 395 · function

```
void AWorldPartitionHLOD::BeginDestroy()
```

AST · строки 395–403

```
397 Если (HasAnyFlags(RF_ClassDefaultObject) && ExactCast<AWorldPartitionHLOD>(this))
399   Вызывает CVarWorldPartitionHLODForceDisableShadows->OnChangedDelegate().RemoveAll(this)
402 Вызывает Super::BeginDestroy()
```

<a id="sym-1362172"></a>

## AWorldPartitionHLOD::OnForceDisableShadowsCVarChanged

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 405 · function

```
void AWorldPartitionHLOD::OnForceDisableShadowsCVarChanged(IConsoleVariable * CVar)
```

AST · строки 405–426

```
407 Объявляет — const bool bShouldCastShadows = (CVar != nullptr) ? !CVar->GetBool() : true;
409 Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
411   Объявляет — UWorld* World = WorldContext.World();
412   Если (!World || !World->IsGameWorld())
414     Переходит к следующей итерации — continue;
417   Цикл — for (TActorIterator<AWorldPartitionHLOD> It(World); It; ++It)
419     Объявляет — AWorldPartitionHLOD * HLODActor = *It;
420     Если (IsValid(HLODActor))
422       Вызывает HLODActor->ApplyCastShadowToComponents(bShouldCastShadows)
```

<a id="sym-1362173"></a>

## AWorldPartitionHLOD::ApplyCastShadowToComponents

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 428 · function

```
void AWorldPartitionHLOD::ApplyCastShadowToComponents(bool bInShouldCastShadows)
```

AST · строки 428–434

```
430 Вызывает ForEachComponent<UPrimitiveComponent>(false, [bInShouldCastShadows](UPrimitiveComponent* PrimitiveComponent) { PrimitiveComponent->SetCastShadow(bInShouldCastShadows); })
```

<a id="sym-1362174"></a>

## AWorldPartitionHLOD::ApplyCastShadowToComponents::__anon15b7709f0402

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 431 · function

```
AWorldPartitionHLOD::ApplyCastShadowToComponents::__anon15b7709f0402(UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 431–433

```
430 Захват лямбды — [bInShouldCastShadows]
432 Вызывает PrimitiveComponent->SetCastShadow(bInShouldCastShadows)
```

<a id="sym-1362175"></a>

## AWorldPartitionHLOD::PreRegisterAllComponents

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 436 · function

```
void AWorldPartitionHLOD::PreRegisterAllComponents()
```

AST · строки 436–490

```
438 Вызывает Super::PreRegisterAllComponents()
440 Если (GWorldPartitionHLODForceDisableShadows && GetWorld() && GetWorld()->IsGameWorld())
442   Вызывает ApplyCastShadowToComponents(false)
445 Ветка препроцессора — #if WITH_EDITOR
448   Если (GetWorld() && !IsRunningCommandlet() && !FApp::IsUnattended())
450     Объявляет — bool bShouldEnableCollision = !GetWorld()->IsGameWorld();
451     Если (GetActorEnableCollision() != bShouldEnableCollision)
453       Вызывает SetActorEnableCollision(bShouldEnableCollision)
454       Вызывает ForEachComponent<UPrimitiveComponent>(false, [bShouldEnableCollision](UPrimitiveComponent* PrimitiveComponent) { bool bShouldEnableCollisionForComponent = bShouldEnableCollision; if (bShouldEnableCollisionForComponent) { if (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(PrimitiveComponent)) { UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh(); int32 NumSectionsWithCollision = StaticMesh ? StaticMesh->GetNumSectionsWithCollision() : 0; int32 NumCollisionPrims = StaticMesh ? (StaticMesh->GetBodySetup() ? StaticMesh->GetBodySetup()->AggGeom.GetElementCount() : 0) : 0; bShouldEnableCollisionForComponent = NumSectionsWithCollision != 0 || NumCollisionPrims != 0; } } PrimitiveComponent->SetCollisionEnabled(bShouldEnableCollisionForComponent ? ECollisionEnabled::QueryOnly : ECollisionEnabled::NoCollision); PrimitiveComponent->SetCollisionResponseToAllChannels(ECollisionResponse::ECR_Ignore); PrimitiveComponent->SetCollisionResponseToChannel(ECC_Visibility, bShouldEnableCollisionForComponent ? ECR_Block : ECR_Ignore); PrimitiveComponent->SetCollisionResponseToChannel(ECC_Camera, bShouldEnableCollisionForComponent ? ECR_Block : ECR_Ignore); })
478 Если (UWorldPartition* WorldPartition = FWorldPartitionHelpers::GetWorldPartition(this))
480   Объявляет — const bool bIsInstancedLevel = WorldPartition->GetTypedOuter<ULevel>()->IsInstancedLevel();
481   Если (bIsInstancedLevel)
483     Вызывает ForEachComponent<USceneComponent>(false, [](USceneComponent* SceneComponent) { // Clear bComputedBoundsOnceForGame so that the bounds are recomputed once SceneComponent->bComputedBoundsOnceForGame = false; })
```

<a id="sym-1362176"></a>

## AWorldPartitionHLOD::PreRegisterAllComponents::__anon15b7709f0502

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 455 · function

```
AWorldPartitionHLOD::PreRegisterAllComponents::__anon15b7709f0502(UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 455–472

```
454 Захват лямбды — [bShouldEnableCollision]
456 Объявляет — bool bShouldEnableCollisionForComponent = bShouldEnableCollision;
457 Если (bShouldEnableCollisionForComponent)
459   Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(PrimitiveComponent))
461     Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
462     Объявляет — int32 NumSectionsWithCollision = StaticMesh ? StaticMesh->GetNumSectionsWithCollision() : 0;
463     Объявляет — int32 NumCollisionPrims = StaticMesh ? (StaticMesh->GetBodySetup() ? StaticMesh->GetBodySetup()->AggGeom.GetElementCount() : 0) : 0;
464     Записывает в bShouldEnableCollisionForComponent значение NumSectionsWithCollision != 0 || NumCollisionPrims != 0
468 Вызывает PrimitiveComponent->SetCollisionEnabled(bShouldEnableCollisionForComponent ? ECollisionEnabled::QueryOnly : ECollisionEnabled::NoCollision)
469 Вызывает PrimitiveComponent->SetCollisionResponseToAllChannels(ECollisionResponse::ECR_Ignore)
470 Вызывает PrimitiveComponent->SetCollisionResponseToChannel(ECC_Visibility, bShouldEnableCollisionForComponent ? ECR_Block : ECR_Ignore)
471 Вызывает PrimitiveComponent->SetCollisionResponseToChannel(ECC_Camera, bShouldEnableCollisionForComponent ? ECR_Block : ECR_Ignore)
```

<a id="sym-1362177"></a>

## AWorldPartitionHLOD::PreRegisterAllComponents::__anon15b7709f0602

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 484 · function

```
AWorldPartitionHLOD::PreRegisterAllComponents::__anon15b7709f0602(USceneComponent* SceneComponent)
```

Лямбда AST · строки 484–487

```
483 Захват лямбды — []
486 Записывает в SceneComponent->bComputedBoundsOnceForGame значение false
```

<a id="sym-1362178"></a>

## AWorldPartitionHLOD::PostRegisterAllComponents

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 492 · function

```
void AWorldPartitionHLOD::PostRegisterAllComponents()
```

AST · строки 492–504

```
494 Вызывает Super::PostRegisterAllComponents()
495 Ветка препроцессора — #if WITH_EDITOR
496   Если (UWorld* World = GetWorld())
498     Если (World->IsEditorWorld())
500       Вызывает HLODActorEditorRegisteredDelegate.Broadcast(this)
```

<a id="sym-1362179"></a>

## AWorldPartitionHLOD::PostUnregisterAllComponents

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 506 · function

```
void AWorldPartitionHLOD::PostUnregisterAllComponents()
```

AST · строки 506–518

```
508 Ветка препроцессора — #if WITH_EDITOR
509   Если (UWorld* World = GetWorld())
511     Если (World->IsEditorWorld())
513       Вызывает HLODActorEditorUnregisteredDelegate.Broadcast(this)
517 Вызывает Super::PostUnregisterAllComponents()
```

<a id="sym-1362180"></a>

## AWorldPartitionHLOD::RerunConstructionScripts

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 521 · function

```
void AWorldPartitionHLOD::RerunConstructionScripts()
```

AST · строки 521–522

```
522 Пустое тело функции.
```

<a id="sym-1362181"></a>

## AWorldPartitionHLOD::OnWorldCleanup

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 524 · function

```
void AWorldPartitionHLOD::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 524–547

```
527 Объявляет — const UWorld* World = GetWorld();
528 Если (World == InWorld)
530   Если (!World->IsGameWorld())
532     Объявляет — UPackage* HLODResourcesPackage = GetHLODResourcesPackage();
535     Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
536     Объявляет — TArray<UObject*> AllAssets = AssetEditorSubsystem->GetAllEditedAssets();
538     Перебор — for (UObject* Asset : AllAssets)
540       Если (Asset->GetPackage() == HLODResourcesPackage)
542         Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(Asset)
```

<a id="sym-1362182"></a>

## AWorldPartitionHLOD::CreateClassActorDesc

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 549 · function

```
TUniquePtr<FWorldPartitionActorDesc> AWorldPartitionHLOD::CreateClassActorDesc() const
```

AST · строки 549–552

```
551 Возвращает TUniquePtr<FWorldPartitionActorDesc>(new FHLODActorDesc())
```

<a id="sym-1362183"></a>

## AWorldPartitionHLOD::SetHLODComponents

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 554 · function

```
void AWorldPartitionHLOD::SetHLODComponents(const TArray<UActorComponent * > & InHLODComponents)
```

AST · строки 554–606

```
556 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AWorldPartitionHLOD::SetHLODComponents)
558 Вызывает Modify()
560 Объявляет — TArray<UActorComponent*> ComponentsToRemove = GetInstanceComponents();
561 Перебор — for (UActorComponent* ComponentToRemove : ComponentsToRemove)
563   Если (ComponentToRemove)
565     Вызывает ComponentToRemove->DestroyComponent()
570 Вызывает check(!IsActorInitialized())
571 Записывает в bReplicates значение false
573 Перебор — for(UActorComponent* Component : InHLODComponents)
575   Вызывает Component->Rename(nullptr, this)
576   Вызывает AddInstanceComponent(Component)
578   Объявляет — const bool ComponentReplicates = Component->GetIsReplicated();
579   Обновляет bReplicates операцией |= с ComponentReplicates
582   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Component))
586     Если (!RootComponent || (!RootComponent->GetIsReplicated() && ComponentReplicates))
588       Записывает в RootComponent значение SceneComponent
592   Вызывает Component->RegisterComponent()
596 Объявляет — const bool bIncludeFromChildActors = false;
597 Вызывает ForEachComponent<USceneComponent>(bIncludeFromChildActors, [&](USceneComponent* Component) { // Skip the root component if (Component != GetRootComponent()) { // Keep world transform intact while attaching to root component Component->AttachToComponent(GetRootComponent(), FAttachmentTransformRules::KeepWorldTransform); } })
```

<a id="sym-1362184"></a>

## AWorldPartitionHLOD::SetHLODComponents::__anon15b7709f0702

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 598 · function

```
AWorldPartitionHLOD::SetHLODComponents::__anon15b7709f0702(USceneComponent* Component)
```

Лямбда AST · строки 598–605

```
597 Захват лямбды — [&]
600 Если (Component != GetRootComponent())
603   Вызывает Component->AttachToComponent(GetRootComponent(), FAttachmentTransformRules::KeepWorldTransform)
```

<a id="sym-1362185"></a>

## AWorldPartitionHLOD::SetSourceActors

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 608 · function

```
void AWorldPartitionHLOD::SetSourceActors(UWorldPartitionHLODSourceActors * InHLODSourceActors)
```

AST · строки 608–612

```
610 Записывает в SourceActors значение InHLODSourceActors
611 Вызывает InputStats.BuildersReferencedAssets.Reset()
```

<a id="sym-1362186"></a>

## AWorldPartitionHLOD::GetSourceActors

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 614 · function

```
const UWorldPartitionHLODSourceActors * AWorldPartitionHLOD::GetSourceActors() const
```

AST · строки 614–617

```
616 Возвращает SourceActors
```

<a id="sym-1362187"></a>

## AWorldPartitionHLOD::GetSourceActors

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 619 · function

```
UWorldPartitionHLODSourceActors * AWorldPartitionHLOD::GetSourceActors()
```

AST · строки 619–622

```
621 Возвращает SourceActors
```

<a id="sym-1362188"></a>

## AWorldPartitionHLOD::SetInputStats

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 624 · function

```
void AWorldPartitionHLOD::SetInputStats(const FHLODBuildInputStats & InInputStats)
```

Выполняет присваивание InputStats из InInputStats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 624–627

```
626 Записывает в InputStats значение InInputStats
```

<a id="sym-1362189"></a>

## AWorldPartitionHLOD::GetInputStats

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 629 · function

```
const FHLODBuildInputStats & AWorldPartitionHLOD::GetInputStats() const
```

Границы Ctags · строки 629–632

```
631 Возвращает InputStats
```

<a id="sym-1362190"></a>

## AWorldPartitionHLOD::SetSourceCellGuid

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 634 · function

```
void AWorldPartitionHLOD::SetSourceCellGuid(const FGuid & InSourceCellGuid)
```

Выполняет присваивание SourceCellGuid из InSourceCellGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 634–637

```
636 Записывает в SourceCellGuid значение InSourceCellGuid
```

<a id="sym-1362191"></a>

## AWorldPartitionHLOD::SetIsStandalone

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 639 · function

```
void AWorldPartitionHLOD::SetIsStandalone(bool bInIsStandalone)
```

AST · строки 639–642

```
641 Записывает в StandaloneHLODGuid значение bInIsStandalone ? GetActorGuid() : FGuid()
```

<a id="sym-1362192"></a>

## AWorldPartitionHLOD::GetHLODBounds

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 644 · function

```
const FBox & AWorldPartitionHLOD::GetHLODBounds() const
```

Границы Ctags · строки 644–647

```
646 Возвращает HLODBounds
```

<a id="sym-1362193"></a>

## AWorldPartitionHLOD::SetHLODBounds

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 649 · function

```
void AWorldPartitionHLOD::SetHLODBounds(const FBox & InBounds)
```

Выполняет присваивание HLODBounds из InBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 649–652

```
651 Записывает в HLODBounds значение InBounds
```

<a id="sym-1362194"></a>

## AWorldPartitionHLOD::GetHLODResourcesPackage

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 654 · function

```
UPackage * AWorldPartitionHLOD::GetHLODResourcesPackage() const
```

AST · строки 654–663

```
656 Если (!HLODResourcesPackagePath.IsNone())
659   Возвращает FindPackage(nullptr, *HLODResourcesPackagePath.ToString())
662 Возвращает GetPackage()
```

<a id="sym-1362195"></a>

## AWorldPartitionHLOD::GetStreamingBounds

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 665 · function

```
void AWorldPartitionHLOD::GetStreamingBounds(FBox & OutRuntimeBounds,FBox & OutEditorBounds) const
```

AST · строки 665–668

```
667 Записывает в OutRuntimeBounds значение OutEditorBounds = HLODBounds
```

<a id="sym-1362196"></a>

## AWorldPartitionHLOD::GetStat

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 670 · function

```
int64 AWorldPartitionHLOD::GetStat(FName InStatName) const
```

AST · строки 670–678

```
672 Если (InStatName == FWorldPartitionHLODStats::MemoryDiskSizeBytes)
674   Объявляет — const FString PackageFileName = GetPackage()->GetLoadedPath().GetLocalFullPath();
675   Возвращает IFileManager::Get().FileSize(*PackageFileName)
677 Возвращает HLODStats.FindRef(InStatName)
```

<a id="sym-1362197"></a>

## AWorldPartitionHLOD::BuildHLOD

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 680 · function

```
bool AWorldPartitionHLOD::BuildHLOD(bool bForceBuild)
```

AST · строки 680–704

```
682 Объявляет — bool bBuiltHLOD = false;
684 Вызывает GetHLODBuildEventDelegate().Broadcast({ FWorldPartitionHLODBuildEvent::EEventType::BeginBuild, this })
686 Объявляет — IWorldPartitionHLODUtilitiesModule* WPHLODUtilitiesModule = FModuleManager::Get().LoadModulePtr<IWorldPartitionHLODUtilitiesModule>("WorldPartitionHLODUtilities");
687 Если (IWorldPartitionHLODUtilities* WPHLODUtilities = WPHLODUtilitiesModule != nullptr ? WPHLODUtilitiesModule->GetUtilities() : nullptr)
689   Объявляет — FHLODBuildParams BuildParams;
690   Записывает в BuildParams.HLODActor значение this
691   Записывает в BuildParams.bForceBuild значение bForceBuild
692   Записывает в bBuiltHLOD значение WPHLODUtilities->BuildHLOD(BuildParams)
699 Вызывает BuildActorTextureStreamingData(this, EMaterialQualityLevel::High, GMaxRHIFeatureLevel)
701 Вызывает GetHLODBuildEventDelegate().Broadcast({ FWorldPartitionHLODBuildEvent::EEventType::EndBuild, this })
703 Возвращает bBuiltHLOD
```

<a id="sym-1362198"></a>

## AWorldPartitionHLOD::ShouldBuildHLOD

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 706 · function

```
bool AWorldPartitionHLOD::ShouldBuildHLOD() const
```

AST · строки 706–721

```
708 Объявляет — bool bDirty = false;
710 Объявляет — IWorldPartitionHLODUtilitiesModule* WPHLODUtilitiesModule = FModuleManager::Get().LoadModulePtr<IWorldPartitionHLODUtilitiesModule>("WorldPartitionHLODUtilities");
711 Если (IWorldPartitionHLODUtilities* WPHLODUtilities = WPHLODUtilitiesModule != nullptr ? WPHLODUtilitiesModule->GetUtilities() : nullptr)
713   Объявляет — FHLODBuildParams BuildParams;
714   Записывает в BuildParams.HLODActor значение const_cast<AWorldPartitionHLOD*>(this)
715   Записывает в BuildParams.bForceBuild значение false
716   Записывает в BuildParams.bTestOnly значение true
717   Записывает в bDirty значение WPHLODUtilities->BuildHLOD(BuildParams)
720 Возвращает bDirty
```

<a id="sym-1362199"></a>

## AWorldPartitionHLOD::GetHLODBuildEventDelegate

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 723 · function

```
FWorldPartitionHLODBuildEventDelegate & AWorldPartitionHLOD::GetHLODBuildEventDelegate()
```

Границы Ctags · строки 723–726

```
725 Возвращает HLODBuildEventDelegate
```

<a id="sym-1362200"></a>

## AWorldPartitionHLOD::GetHLODActorEditorRegisteredDelegate

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 728 · function

```
FWorldPartitionHLODActorEditorRegisteredDelegate & AWorldPartitionHLOD::GetHLODActorEditorRegisteredDelegate()
```

Границы Ctags · строки 728–731

```
730 Возвращает HLODActorEditorRegisteredDelegate
```

<a id="sym-1362201"></a>

## AWorldPartitionHLOD::GetHLODActorEditorUnregisteredDelegate

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 733 · function

```
FWorldPartitionHLODActorEditorUnregisteredDelegate & AWorldPartitionHLOD::GetHLODActorEditorUnregisteredDelegate()
```

Границы Ctags · строки 733–736

```
735 Возвращает HLODActorEditorUnregisteredDelegate
```

<a id="sym-1362202"></a>

## AWorldPartitionHLOD::GenerateHLODBuildReportHeaderString

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 744 · function

```
FString AWorldPartitionHLOD::GenerateHLODBuildReportHeaderString() const
```

AST · строки 744–781

```
746 Объявляет — TStringBuilder<1024> BuildReportHeader;
749 Объявляет — FString BuildVersion = FApp::GetBuildVersion();
750 Объявляет — FString EngineVersion = FEngineVersion::Current().ToString();
751 Объявляет — FString ExecutingJobURL = FApp::GetExecutingJobURL();
752 Объявляет — FString Platform = ANSI_TO_TCHAR(FPlatformProperties::IniPlatformName());
753 Объявляет — FString BuildConfiguration = LexToString(FApp::GetBuildConfiguration());
754 Объявляет — FString CommandLine = FCommandLine::Get();
755 Вызывает CommandLine.TrimStartAndEndInline()
756 Вызывает CommandLine.ReplaceInline(TEXT("\n"), TEXT(""))
757 Вызывает CommandLine.ReplaceInline(TEXT("\r"), TEXT(""))
758 Объявляет — FString EngineMode = FGenericPlatformMisc::GetEngineMode();
759 Объявляет — FString GraphicsRHI = !FApp::GetGraphicsRHI().IsEmpty() ? FApp::GetGraphicsRHI() : TEXT("NullRHI");
760 Объявляет — FString DateTimeUTC = FDateTime::UtcNow().ToString(TEXT("%Y-%m-%d %H:%M:%S"));
762 Операция — BuildReportHeader << HLODLastBuildInfoSectionHeader << LINE_TERMINATOR
763 Операция — BuildReportHeader << TEXT(" * BuildVersion:       ") << BuildVersion << LINE_TERMINATOR
764 Операция — BuildReportHeader << TEXT(" * EngineVersion:      ") << EngineVersion << LINE_TERMINATOR
765 Операция — BuildReportHeader << TEXT(" * ExecutingJobURL:    ") << ExecutingJobURL << LINE_TERMINATOR
766 Операция — BuildReportHeader << TEXT(" * Platform:           ") << Platform << LINE_TERMINATOR
767 Операция — BuildReportHeader << TEXT(" * BuildConfiguration: ") << BuildConfiguration << LINE_TERMINATOR
768 Операция — BuildReportHeader << TEXT(" * CommandLine:        ") << CommandLine << LINE_TERMINATOR
769 Операция — BuildReportHeader << TEXT(" * EngineMode:         ") << EngineMode << LINE_TERMINATOR
770 Операция — BuildReportHeader << TEXT(" * GraphicsRHI:        ") << GraphicsRHI << LINE_TERMINATOR
771 Операция — BuildReportHeader << TEXT(" * DateTimeUTC:        ") << DateTimeUTC << LINE_TERMINATOR
772 Операция — BuildReportHeader << LINE_TERMINATOR
774 Объявляет — FString ActorDesc = CreateActorDesc()->ToString(FWorldPartitionActorDesc::EToStringMode::ForDiff).TrimEnd();
776 Операция — BuildReportHeader << HLODActorDetailsSectionHeader << LINE_TERMINATOR
777 Операция — BuildReportHeader << TEXT(" * HLOD Actor Descriptor:   ") << LINE_TERMINATOR << TEXT("\t") << ActorDesc << LINE_TERMINATOR
778 Операция — BuildReportHeader << TEXT(" * HLOD Actor IsStandalone: ") << (IsStandalone() ? TEXT("1") : TEXT("0")) << LINE_TERMINATOR
780 Возвращает FString(BuildReportHeader)
```

<a id="sym-1362203"></a>

## AWorldPartitionHLOD::UpdateHLODBuildReportHeader

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 783 · function

```
void AWorldPartitionHLOD::UpdateHLODBuildReportHeader()
```

AST · строки 783–828

```
803 Объявляет — FString BuildReportContent;
804 Объявляет — int32 Pos = HLODBuildReport.Find(HLODBuildDetailsSectionHeader);
805 Если (Pos != INDEX_NONE)
807   Вызывает HLODBuildReport.RightChopInline(Pos, EAllowShrinking::No)
808   Записывает в BuildReportContent значение MoveTemp(HLODBuildReport)
810 Иначе
813   Записывает в BuildReportContent значение LINE_TERMINATOR
814   Обновляет BuildReportContent операцией += с HLODBuildDetailsSectionHeader
815   Обновляет BuildReportContent операцией += с LINE_TERMINATOR
816   Обновляет BuildReportContent операцией += с HLOD_REPORT_END
817   Обновляет BuildReportContent операцией += с LINE_TERMINATOR
820 Вызывает HLODBuildReport.Reset()
822 Обновляет HLODBuildReport операцией += с LINE_TERMINATOR
823 Обновляет HLODBuildReport операцией += с HLOD_REPORT_BEGIN
824 Обновляет HLODBuildReport операцией += с LINE_TERMINATOR
825 Обновляет HLODBuildReport операцией += с GenerateHLODBuildReportHeaderString()
826 Обновляет HLODBuildReport операцией += с LINE_TERMINATOR
827 Обновляет HLODBuildReport операцией += с BuildReportContent
```

<a id="sym-1362204"></a>

## AWorldPartitionHLOD::UpdateHLODBuildReportContent

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 830 · function

```
void AWorldPartitionHLOD::UpdateHLODBuildReportContent()
```

AST · строки 830–854

```
832 Вызывает HLODBuildReport.Reset()
834 Обновляет HLODBuildReport операцией += с LINE_TERMINATOR
835 Обновляет HLODBuildReport операцией += с HLOD_REPORT_BEGIN
836 Обновляет HLODBuildReport операцией += с LINE_TERMINATOR
837 Обновляет HLODBuildReport операцией += с GenerateHLODBuildReportHeaderString()
838 Обновляет HLODBuildReport операцией += с LINE_TERMINATOR
839 Обновляет HLODBuildReport операцией += с HLODBuildDetailsSectionHeader
840 Обновляет HLODBuildReport операцией += с LINE_TERMINATOR
842 Перебор — for (const TObjectPtr<UHLODRebuildPolicyData>& HLODRebuildPolicyData : HLODRebuildPolicyDataSet)
844   Объявляет — FString HLODPolicyDataString = HLODRebuildPolicyData->ToString();
845   Если (!HLODPolicyDataString.IsEmpty())
847     Обновляет HLODBuildReport операцией += с HLODPolicyDataString.TrimEnd()
848     Обновляет HLODBuildReport операцией += с LINE_TERMINATOR
852 Обновляет HLODBuildReport операцией += с HLOD_REPORT_END
853 Обновляет HLODBuildReport операцией += с LINE_TERMINATOR
```

<a id="sym-1362205"></a>

## AWorldPartitionHLOD::ExportHLODAssets

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 856 · function

```
TArray<UObject * > AWorldPartitionHLOD::ExportHLODAssets(const FExportHLODAssetsParams & ExportHLODAssetsParams,FString & OutErrorMessage) const
```

AST · строки 856–1094

```
858 Объявляет — TArray<UObject*> ExportedAssets;
859 Записывает в OutErrorMessage значение TEXT("")
861 Объявляет — auto ShouldExportAsset = [ResourcesPackage = GetHLODResourcesPackage()](const UObject* InAsset) { // Skip null entries and assets that are not in the HLOD package (no need for export) return InAsset && InAsset->IsInPackage(ResourcesPackage); };
868 Объявляет — UStaticMeshComponent* MeshComp = FindComponentByClass<UStaticMeshComponent>();
869 Если (!MeshComp)
871   Возвращает ExportedAssets
874 Объявляет — UStaticMesh* StaticMesh = MeshComp->GetStaticMesh();
875 Если (!ShouldExportAsset(StaticMesh))
877   Возвращает ExportedAssets
880 Объявляет — FString ExportRootPath = ExportHLODAssetsParams.ExportRootPath.Path;
881 Вызывает FPaths::NormalizeDirectoryName(ExportRootPath)
883 Если (ExportRootPath.IsEmpty() || !FPackageName::IsValidLongPackageName(ExportRootPath))
885   Записывает в OutErrorMessage значение FString::Printf(TEXT("Invalid export path: %s"), *ExportRootPath)
886   Возвращает ExportedAssets
889 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
891 Объявляет — FString MeshPackagePath = ExportRootPath / GetActorLabel();
892 Объявляет — FString MeshAssetName = FPackageName::GetLongPackageAssetName(MeshPackagePath);
893 Объявляет — FString AssetsRootPath = FPackageName::GetLongPackagePath(MeshPackagePath);
895 Если (EditorAssetSubsystem->DoesAssetExist(MeshPackagePath))
897   Записывает в OutErrorMessage значение FString::Printf(TEXT("Mesh asset already exists at %s"), *MeshPackagePath)
898   Возвращает ExportedAssets
902 Цикл — for (int32 MatIndex = 0; MatIndex < StaticMesh->GetStaticMaterials().Num(); ++MatIndex)
904   Объявляет — UMaterialInterface* Mat = MeshComp->GetMaterial(MatIndex);
907   Если (!ShouldExportAsset(Mat))
909     Переходит к следующей итерации — continue;
912   Объявляет — FString MatPath = AssetsRootPath / Mat->GetName();
913   Если (EditorAssetSubsystem->DoesAssetExist(MatPath))
915     Записывает в OutErrorMessage значение FString::Printf(TEXT("Material asset already exists at %s"), *MatPath)
916     Возвращает ExportedAssets
919   Объявляет — TArray<UTexture*> UsedTextures;
920   Вызывает Mat->GetUsedTextures(UsedTextures)
921   Перебор — for (UTexture* Tex : UsedTextures)
924     Если (!ShouldExportAsset(Tex))
926       Переходит к следующей итерации — continue;
929     Объявляет — FString TexPath = AssetsRootPath / Tex->GetName();
930     Если (EditorAssetSubsystem->DoesAssetExist(TexPath))
932       Записывает в OutErrorMessage значение FString::Printf(TEXT("Texture asset already exists at %s"), *TexPath)
933       Возвращает ExportedAssets
938 Если (ExportHLODAssetsParams.bTestExportOnly)
940   Записывает в OutErrorMessage значение TEXT("")
941   Возвращает ExportedAssets
945 Объявляет — UPackage* MeshPackage = CreatePackage(*MeshPackagePath);
946 Объявляет — UStaticMesh* NewMesh = DuplicateObject<UStaticMesh>(StaticMesh, MeshPackage, *MeshAssetName);
947 Если (!NewMesh)
949   Записывает в OutErrorMessage значение TEXT("Failed to duplicate static mesh.")
950   Возвращает ExportedAssets
954 Если (ExportHLODAssetsParams.MeshOrigin == EExportHLODMeshOrigin::Actor)
956   Объявляет — FVector Offset = -GetActorLocation();
959   Если (NewMesh->IsMeshDescriptionValid(0))
961     Объявляет — FMeshDescription* MeshDesc = NewMesh->GetMeshDescription(0);
962     Если (MeshDesc)
964       Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = MeshDesc->GetVertexPositions();
965       Перебор — for (const FVertexID VertexID : MeshDesc->Vertices().GetElementIDs())
967         Обновляет VertexPositions[VertexID] операцией += с (FVector3f)Offset
969       Вызывает NewMesh->CommitMeshDescription(0)
974   Перебор — for (UStaticMeshSocket* Socket : NewMesh->Sockets)
976     Если (Socket)
978       Обновляет Socket->RelativeLocation операцией += с Offset
983   Если (NewMesh->GetBodySetup())
985     Объявляет — UBodySetup* Body = NewMesh->GetBodySetup();
987     Перебор — for (FKConvexElem& Convex : Body->AggGeom.ConvexElems)
989       Перебор — for (FVector& V : Convex.VertexData)
991         Обновляет V операцией += с Offset
993       Вызывает Convex.UpdateElemBox()
995     Перебор — for (FKBoxElem& Elem : Body->AggGeom.BoxElems)
997       Обновляет Elem.Center операцией += с Offset
1000     Перебор — for (FKSphereElem& Elem : Body->AggGeom.SphereElems)
1002       Обновляет Elem.Center операцией += с Offset
1005     Перебор — for (FKSphylElem& Elem : Body->AggGeom.SphylElems)
1007       Обновляет Elem.Center операцией += с Offset
1010     Вызывает Body->InvalidatePhysicsData()
1011     Вызывает Body->CreatePhysicsMeshes()
1016 Объявляет — auto OnAssetExported = [&ExportedAssets](UObject* InAsset) { InAsset->SetFlags(RF_Public | RF_Standalone); FAssetRegistryModule::AssetCreated(InAsset); InAsset->MarkPackageDirty(); InAsset->PostEditChange(); ExportedAssets.Add(InAsset); };
1026 Объявляет — TMap<UMaterialInterface*, UMaterialInterface*> DuplicatedMaterials;
1027 Объявляет — TMap<UTexture*, UTexture*> DuplicatedTextures;
1028 Цикл — for (int32 MatIndex = 0; MatIndex < StaticMesh->GetStaticMaterials().Num(); ++MatIndex)
1030   Объявляет — UMaterialInterface* Mat = MeshComp->GetMaterial(MatIndex);
1033   Если (!ShouldExportAsset(Mat))
1035     Переходит к следующей итерации — continue;
1039   Если (DuplicatedMaterials.Contains(Mat))
1041     Переходит к следующей итерации — continue;
1044   Объявляет — FString MatPath = AssetsRootPath / Mat->GetName();
1045   Объявляет — UPackage* MatPackage = CreatePackage(*MatPath);
1046   Объявляет — UMaterialInterface* NewMat = DuplicateObject<UMaterialInterface>(Mat, MatPackage, *Mat->GetName());
1048   Если (NewMat)
1050     Вызывает DuplicatedMaterials.Emplace(Mat, NewMat)
1052     Объявляет — TArray<UTexture*> UsedTextures;
1053     Вызывает NewMat->GetUsedTextures(UsedTextures)
1055     Перебор — for (UTexture* Tex : UsedTextures)
1058       Если (!ShouldExportAsset(Tex))
1060         Переходит к следующей итерации — continue;
1064       Если (DuplicatedTextures.Contains(Tex))
1066         Переходит к следующей итерации — continue;
1069       Объявляет — FString TexPath = AssetsRootPath / Tex->GetName();
1070       Объявляет — UPackage* TexPackage = CreatePackage(*TexPath);
1071       Объявляет — UTexture* NewTex = DuplicateObject<UTexture>(Tex, TexPackage, *Tex->GetName());
1072       Если (NewTex)
1074         Вызывает DuplicatedTextures.Emplace(Tex, NewTex)
1075         Вызывает OnAssetExported(NewTex)
1080     Объявляет — FArchiveReplaceObjectRef<UTexture> MeshReplacer(NewMat, DuplicatedTextures);
1082     Вызывает OnAssetExported(NewMat)
1087 Объявляет — FArchiveReplaceObjectRef<UMaterialInterface> MeshReplacer(NewMesh, DuplicatedMaterials);
1089 Вызывает OnAssetExported(NewMesh)
1091 Записывает в OutErrorMessage значение TEXT("")
1093 Возвращает ExportedAssets
```

<a id="sym-1362206"></a>

## AWorldPartitionHLOD::ExportHLODAssets::__anon15b7709f0802

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 862 · function

```
AWorldPartitionHLOD::ExportHLODAssets::__anon15b7709f0802(const UObject* InAsset)
```

Лямбда AST · строки 862–865

```
861 Захват лямбды — [ResourcesPackage = GetHLODResourcesPackage()]
864 Возвращает InAsset && InAsset->IsInPackage(ResourcesPackage)
```

<a id="sym-1362207"></a>

## AWorldPartitionHLOD::ExportHLODAssets::__anon15b7709f0902

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 1017 · function

```
AWorldPartitionHLOD::ExportHLODAssets::__anon15b7709f0902(UObject* InAsset)
```

Лямбда AST · строки 1017–1023

```
1016 Захват лямбды — [&ExportedAssets]
1018 Вызывает InAsset->SetFlags(RF_Public | RF_Standalone)
1019 Вызывает FAssetRegistryModule::AssetCreated(InAsset)
1020 Вызывает InAsset->MarkPackageDirty()
1021 Вызывает InAsset->PostEditChange()
1022 Вызывает ExportedAssets.Add(InAsset)
```

<a id="sym-1362208"></a>

## AWorldPartitionHLOD::GetHLODRebuildPolicyDataSet

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 1096 · function

```
const FHLODRebuildPolicyDataSet & AWorldPartitionHLOD::GetHLODRebuildPolicyDataSet() const
```

Границы Ctags · строки 1096–1099

```
1098 Возвращает HLODRebuildPolicyDataSet
```

<a id="sym-1362209"></a>

## AWorldPartitionHLOD::SetHLODRebuildPolicyDataSet

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActor.cpp, строка 1101 · function

```
void AWorldPartitionHLOD::SetHLODRebuildPolicyDataSet(const FHLODRebuildPolicyDataSet & InHLODRebuildPolicyDataSet)
```

AST · строки 1101–1111

```
1103 Записывает в HLODRebuildPolicyDataSet значение InHLODRebuildPolicyDataSet
1105 Перебор — for (TObjectPtr<UHLODRebuildPolicyData>& HLODRebuildPolicyData : HLODRebuildPolicyDataSet)
1107   Вызывает HLODRebuildPolicyData->Rename(nullptr, this, REN_None)
1110 Вызывает UpdateHLODBuildReportContent()
```

<a id="sym-1362210"></a>

## FHLODActorDesc::FHLODActorDesc

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActorDesc.cpp, строка 22 · function

```
FHLODActorDesc::FHLODActorDesc()
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-1362211"></a>

## FHLODActorDesc::GetStat

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActorDesc.cpp, строка 25 · function

```
int64 FHLODActorDesc::GetStat(FName InStatName) const
```

AST · строки 25–34

```
27 Если (InStatName == FWorldPartitionHLODStats::MemoryDiskSizeBytes)
29   Объявляет — FString PackageFileName = GetActorPackage().ToString();
30   Вызывает FPackageName::TryConvertLongPackageNameToFilename(GetActorPackage().ToString(), PackageFileName, FPackageName::GetAssetPackageExtension())
31   Возвращает IFileManager::Get().FileSize(*PackageFileName)
33 Возвращает HLODStats.FindRef(InStatName)
```

<a id="sym-1362212"></a>

## FHLODActorDesc::Init

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActorDesc.cpp, строка 36 · function

```
void FHLODActorDesc::Init(const AActor * InActor)
```

AST · строки 36–78

```
38 Вызывает FWorldPartitionActorDesc::Init(InActor)
40 Объявляет — const UWorldPartition* WorldPartition = InActor->GetWorld() ? InActor->GetWorld()->GetWorldPartition() : nullptr;
41 Объявляет — const AWorldPartitionHLOD* HLODActor = CastChecked<AWorldPartitionHLOD>(InActor);
42 Объявляет — const UWorldPartitionHLODSourceActors* HLODSourceActors = HLODActor->GetSourceActors();
43 Объявляет — const UWorldPartitionHLODSourceActorsFromCell* HLODCellSourceActors = Cast<UWorldPartitionHLODSourceActorsFromCell>(HLODSourceActors);
45 Если (HLODCellSourceActors && WorldPartition)
47   Перебор — for (const FWorldPartitionRuntimeCellObjectMapping& SubActor : HLODCellSourceActors->GetActors())
49     Если (SubActor.ContainerID.IsMainContainer())
51       Объявляет — const FWorldPartitionActorDescInstance* SubActorDescInstance = WorldPartition->GetActorDescInstance(SubActor.ActorInstanceGuid);
52       Если (SubActorDescInstance && SubActorDescInstance->GetActorNativeClass()->IsChildOf<AWorldPartitionHLOD>())
54         Вызывает ChildHLODActors.Add(SubActor.ActorInstanceGuid)
57     Иначе
57       Если (WorldPartition->IsStandaloneHLODWorld())
59         Объявляет — UClass* NativeClassPtr = FWorldPartitionActorDescUtils::GetActorNativeClassFromString(SubActor.NativeClass.ToString());
60         Если (NativeClassPtr && NativeClassPtr->IsChildOf<AWorldPartitionHLOD>())
62           Вызывает ExternalChildHLODActors.Add(SubActor.ActorInstanceGuid)
68 Если (HLODSourceActors)
70   Записывает в SourceHLODLayer значение FTopLevelAssetPath(HLODSourceActors->GetHLODLayer())
73 Записывает в HLODStats значение HLODActor->GetStats()
75 Объявляет — FVector Origin, Extent;
76 Вызывает HLODActor->GetActorBounds(false, Origin, Extent)
77 Вызывает SetEditorBounds(FBox::BuildAABB(Origin, Extent))
```

<a id="sym-1362213"></a>

## operator <<

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActorDesc.cpp, строка 87 · function

```
FArchive & operator <<(FArchive & Ar,FHLODSubActorDescDeprecated & SubActor)
```

Границы Ctags · строки 87–102

```
89 Операция — Ar << SubActor.ActorGuid
91 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WorldPartitionFActorContainerIDu64ToGuid)
93   Объявляет — uint64 ContainerID;
94   Операция — Ar << ContainerID
96 Иначе
98   Операция — Ar << SubActor.ContainerID
101 Возвращает Ar
```

<a id="sym-1362214"></a>

## FHLODActorDesc::Serialize

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActorDesc.cpp, строка 104 · function

```
void FHLODActorDesc::Serialize(FArchive & Ar)
```

AST · строки 104–183

```
106 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
107 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
108 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
110 Вызывает FWorldPartitionActorDesc::Serialize(Ar)
112 Если (!bIsDefaultActorDesc)
114   Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::WorldPartitionHLODActorDescSerializeHLODSubActors)
116     Объявляет — TArray<FGuid> SubActors;
117     Операция — Ar << SubActors
119   Иначе
119     Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WorldPartitionHLODSourceActorsRefactor)
121       Объявляет — TArray<FHLODSubActorDescDeprecated> HLODSubActors;
122       Операция — Ar << HLODSubActors
124     Иначе
126       Операция — Ar << ChildHLODActors
129   Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::WorldPartitionHLODActorDescSerializeHLODLayer)
131     Объявляет — FString HLODLayer_Deprecated;
132     Операция — Ar << HLODLayer_Deprecated
135   Объявляет — const bool bSerializeCellHash = Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::WorldPartitionHLODActorDescSerializeCellHash && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WorldPartitionHLODActorDescSerializeStats;
137   Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::WorldPartitionHLODActorDescSerializeCellHash)
139     Объявляет — uint64 CellHash_Deprecated;
140     Операция — Ar << CellHash_Deprecated
143   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WorldPartitionActorDescSerializeActorIsRuntimeOnly)
145     Записывает в bActorIsRuntimeOnly значение true
148   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::WorldPartitionHLODActorDescSerializeStats)
150     Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WorldPartitionHLODActorUseSourceCellGuid)
152       Объявляет — FName SourceCellName;
153       Операция — Ar << SourceCellName
156     Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WorldPartitionHLODActorDescSerializeSourceHLODLayer)
158       Объявляет — FString SourceHLODLayerName;
159       Операция — Ar << SourceHLODLayerName
162     Операция — Ar << HLODStats
165   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::WorldPartitionHLODActorDescSerializeSourceHLODLayer)
167     Операция — Ar << SourceHLODLayer
170   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::WorldPartitionHLODActorDescSerializeEditorBounds)
172     Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WorldPartitionActorDescSerializeEditorBounds)
174       Операция — Ar << EditorBounds
178   Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) >= FUE5ReleaseStreamObjectVersion::WorldPartitionAddStandaloneHLODSupport)
180     Операция — Ar << ExternalChildHLODActors
```

<a id="sym-1362215"></a>

## FHLODActorDesc::Equals

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActorDesc.cpp, строка 185 · function

```
bool FHLODActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

AST · строки 185–197

```
187 Если (FWorldPartitionActorDesc::Equals(Other))
189   Объявляет — const FHLODActorDesc& HLODActorDesc = *(FHLODActorDesc*)Other;
190   Возвращает SourceHLODLayer == HLODActorDesc.SourceHLODLayer && HLODStats.OrderIndependentCompareEqual(HLODActorDesc.HLODStats) && CompareUnsortedArrays(ChildHLODActors, HLODActorDesc.ChildHLODActors) && CompareUnsortedArrays(ExternalChildHLODActors, HLODActorDesc.ExternalChildHLODActors) && EditorBounds == HLODActorDesc.EditorBounds
196 Возвращает false
```

<a id="sym-1362216"></a>

## FHLODActorDesc::EqualsUnbuilt

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActorDesc.cpp, строка 199 · function

```
bool FHLODActorDesc::EqualsUnbuilt(const FHLODActorDesc & Other) const
```

AST · строки 199–217

```
201 Возвращает Guid == Other.Guid && BaseClass == Other.BaseClass && NativeClass == Other.NativeClass && ActorLabel == Other.ActorLabel && RuntimeGrid == Other.RuntimeGrid && bIsSpatiallyLoaded == Other.bIsSpatiallyLoaded && bActorIsRuntimeOnly == Other.bActorIsRuntimeOnly && bActorIsMainWorldOnly == Other.bActorIsMainWorldOnly && HLODLayer == Other.HLODLayer && ContentBundleGuid == Other.ContentBundleGuid && ComponentDescs == Other.ComponentDescs && CompareUnsortedArrays(DataLayers, Other.DataLayers) && CompareUnsortedArrays(Tags, Other.Tags) && Properties == Other.Properties && ExternalDataLayerAsset == Other.ExternalDataLayerAsset && SourceHLODLayer == Other.SourceHLODLayer
```

<a id="sym-1362217"></a>

## FHLODActorDesc::IsRuntimeRelevant

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActorDesc.cpp, строка 219 · function

```
bool FHLODActorDesc::IsRuntimeRelevant(const FWorldPartitionActorDescInstance * InActorDescInstance) const
```

AST · строки 219–222

```
221 Возвращает !InActorDescInstance->GetForceNonSpatiallyLoaded()
```

<a id="sym-1362218"></a>

## UHLODActorExternalResources::PreSave

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODActorExternalResources.cpp, строка 11 · function

```
void UHLODActorExternalResources::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 11–25

```
13 Вызывает Super::PreSave(ObjectSaveContext)
15 Если (ObjectSaveContext.IsCooking())
17   Перебор — for (UObject* Resource : Resources)
19     Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Resource))
21       Вызывает UE::Private::HLOD::RemoveCollisionData(StaticMesh)
```

<a id="sym-1362219"></a>

## UWorldPartitionHLODBlueprintLibrary::BuildHLODForActors

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBlueprintLibrary.cpp, строка 13 · function

```
bool UWorldPartitionHLODBlueprintLibrary::BuildHLODForActors(const TArray<AActor * > & InActors)
```

AST · строки 13–37

```
15 Ветка препроцессора — #if WITH_EDITOR
16   Если (UWorld* World = GEditor->GetEditorWorldContext().World())
18     Объявляет — TArray<FBox> FilterVolumes;
19     Перебор — for (const AActor* Actor : InActors)
21       Если (IsValid(Actor))
23         Объявляет — FBox RuntimeBounds;
24         Объявляет — FBox EditorBounds;
25         Вызывает Actor->GetStreamingBounds(RuntimeBounds, EditorBounds)
26         Вызывает FilterVolumes.Add(RuntimeBounds)
30     Если (FilterVolumes.Num() > 0)
32       Возвращает UWorldPartitionHLODsBuilder::BuildWithFilters(World, { MakeShared<FHLODCreationVolumeFilter>(MoveTemp(FilterVolumes)) })
36 Возвращает false
```

<a id="sym-1362220"></a>

## UWorldPartitionHLODBlueprintLibrary::BuildHLODForVolume

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBlueprintLibrary.cpp, строка 39 · function

```
bool UWorldPartitionHLODBlueprintLibrary::BuildHLODForVolume(const FBox & InBox)
```

AST · строки 39–49

```
41 Ветка препроцессора — #if WITH_EDITOR
42   Если (UWorld* World = GEditor->GetEditorWorldContext().World())
44     Объявляет — TArray<FBox> FilterVolumes = { InBox };
45     Возвращает UWorldPartitionHLODsBuilder::BuildWithFilters(World, { MakeShared<FHLODCreationVolumeFilter>(MoveTemp(FilterVolumes)) })
48 Возвращает false
```

<a id="sym-1362221"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBuilder.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY(LogHLODBuilder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1362222"></a>

## UHLODBuilder::UHLODBuilder

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBuilder.cpp, строка 29 · function

```
UHLODBuilder::UHLODBuilder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 29–36

```
30 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , HLODInstancedStaticMeshComponentClass(UHLODInstancedStaticMeshComponent::StaticClass()) , HLODInstancedSkinnedMeshComponentClass(UHLODInstancedSkinnedMeshComponent::StaticClass())
35 Пустое тело функции.
```

<a id="sym-1362223"></a>

## UNullHLODBuilder::UNullHLODBuilder

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBuilder.cpp, строка 38 · function

```
UNullHLODBuilder::UNullHLODBuilder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 38–41

```
39 Инициализирует — : Super(ObjectInitializer)
40 Пустое тело функции.
```

<a id="sym-1362224"></a>

## UHLODBuilderSettings::UHLODBuilderSettings

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBuilder.cpp, строка 43 · function

```
UHLODBuilderSettings::UHLODBuilderSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 43–46

```
44 Инициализирует — : Super(ObjectInitializer)
45 Пустое тело функции.
```

<a id="sym-1362225"></a>

## UHLODBuilder::GetSettingsClass

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBuilder.cpp, строка 50 · function

```
TSubclassOf<UHLODBuilderSettings> UHLODBuilder::GetSettingsClass() const
```

Возвращает результат UHLODBuilderSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает UHLODBuilderSettings::StaticClass()
```

<a id="sym-1362226"></a>

## UHLODBuilder::SetHLODBuilderSettings

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBuilder.cpp, строка 55 · function

```
void UHLODBuilder::SetHLODBuilderSettings(const UHLODBuilderSettings * InHLODBuilderSettings)
```

AST · строки 55–59

```
57 Вызывает check(InHLODBuilderSettings->IsA(GetSettingsClass()))
58 Записывает в HLODBuilderSettings значение InHLODBuilderSettings
```

<a id="sym-1362227"></a>

## UHLODBuilder::RequiresWarmup

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBuilder.cpp, строка 61 · function

```
bool UHLODBuilder::RequiresWarmup() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–64

```
63 Возвращает true
```

<a id="sym-1362228"></a>

## UHLODBuilder::ComputeHLODHash

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBuilder.cpp, строка 66 · function

```
bool UHLODBuilder::ComputeHLODHash(FHLODHashBuilder & HashBuilder,const UActorComponent * InSourceComponent) const
```

AST · строки 66–70

```
68 Вызывает InSourceComponent->ComputeHLODHash(HashBuilder)
69 Возвращает true
```

<a id="sym-1362229"></a>

## UHLODBuilder::ComputeHLODHash

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBuilder.cpp, строка 72 · function

```
void UHLODBuilder::ComputeHLODHash(FHLODHashBuilder & HashBuilder,const TArray<UActorComponent * > & InSourceComponents)
```

AST · строки 72–112

```
77 Объявляет — uint32 AccumulatedHash = HashBuilder.GetCrc();
80 Объявляет — TArray<uint32> ComponentsHashes;
82 Перебор — for (UActorComponent* SourceComponent : InSourceComponents)
84   Объявляет — FHLODHashScope HashScope(HashBuilder, SourceComponent, FHLODHashScope::EFlags::ResetHash);
86   Объявляет — TSubclassOf<UHLODBuilder> HLODBuilderClass = SourceComponent->GetCustomHLODBuilderClass();
87   Если (!HLODBuilderClass)
89     Записывает в HLODBuilderClass значение UHLODBuilder::StaticClass()
92   Объявляет — bool bValidHash = HLODBuilderClass->GetDefaultObject<UHLODBuilder>()->ComputeHLODHash(HashBuilder, SourceComponent);
93   Если (bValidHash)
95     Вызывает ComponentsHashes.Add(HashBuilder.GetCrc())
97   Иначе
99     Вызывает UE_LOGF(LogHLODBuilder, Warning, "Can't compute HLOD hash for component of type %ls, assuming it is dirty.", *SourceComponent->GetClass()->GetName())
100     Вызывает ComponentsHashes.Add(FMath::Rand())
105 Вызывает ComponentsHashes.Sort()
109 Вызывает HashBuilder.Reset()
110 Операция — HashBuilder << AccumulatedHash
111 Операция — HashBuilder << ComponentsHashes
```

<a id="sym-1362230"></a>

## UHLODBuilder::GetInstancedStaticMeshComponentClass

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBuilder.cpp, строка 114 · function

```
TSubclassOf<UHLODInstancedStaticMeshComponent> UHLODBuilder::GetInstancedStaticMeshComponentClass()
```

AST · строки 114–127

```
116 Объявляет — TSubclassOf<UHLODInstancedStaticMeshComponent> ISMClass = StaticClass()->GetDefaultObject<UHLODBuilder>()->HLODInstancedStaticMeshComponentClass;
117 Если (!ISMClass)
119   Объявляет — FString ConfigValue;
120   Вызывает GConfig->GetString(TEXT("/Script/Engine.HLODBuilder"), TEXT("HLODInstancedStaticMeshComponentClass"), ConfigValue, GEditorIni)
121   Вызывает UE_LOGF(LogHLODBuilder, Error, "Could not resolve the class specified for HLODInstancedStaticMeshComponentClass. Config value was %ls", *ConfigValue)
124   Записывает в ISMClass значение UHLODInstancedStaticMeshComponent::StaticClass()
126 Возвращает ISMClass
```

<a id="sym-1362231"></a>

## UHLODBuilder::GetInstancedSkinnedMeshComponentClass

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBuilder.cpp, строка 129 · function

```
TSubclassOf<UHLODInstancedSkinnedMeshComponent> UHLODBuilder::GetInstancedSkinnedMeshComponentClass()
```

AST · строки 129–142

```
131 Объявляет — TSubclassOf<UHLODInstancedSkinnedMeshComponent> ISMClass = StaticClass()->GetDefaultObject<UHLODBuilder>()->HLODInstancedSkinnedMeshComponentClass;
132 Если (!ISMClass)
134   Объявляет — FString ConfigValue;
135   Вызывает GConfig->GetString(TEXT("/Script/Engine.HLODBuilder"), TEXT("HLODInstancedSkinnedMeshComponentClass"), ConfigValue, GEditorIni)
136   Вызывает UE_LOGF(LogHLODBuilder, Error, "Could not resolve the class specified for HLODInstancedSkinnedMeshComponentClass. Config value was %ls", *ConfigValue)
139   Записывает в ISMClass значение UHLODInstancedSkinnedMeshComponent::StaticClass()
141 Возвращает ISMClass
```

<a id="sym-1362232"></a>

## __anonb4da226d0111::FInstancedStaticMeshBatch::FInstancedStaticMeshBatch

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBuilder.cpp, строка 151 · function

```
__anonb4da226d0111::FInstancedStaticMeshBatch::FInstancedStaticMeshBatch()
```

AST · строки 151–154

```
152 Инициализирует — : ISMComponentBatcher(/*bBuildMappingInfo=*/true)
153 Пустое тело функции.
```

<a id="sym-1362233"></a>

## UHLODBuilder::BatchInstances

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBuilder.cpp, строка 164 · function

```
TArray<UActorComponent * > UHLODBuilder::BatchInstances(const TArray<UActorComponent * > & InSourceComponents)
```

AST · строки 164–167

```
166 Возвращает BatchInstances(InSourceComponents, [](const FBox& InBox) { return true; })
```

<a id="sym-1362234"></a>

## UHLODBuilder::BatchInstances::__anonb4da226d0202

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBuilder.cpp, строка 166 · function

```
UHLODBuilder::BatchInstances::__anonb4da226d0202(const FBox& InBox)
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — []
166 Возвращает true
```

<a id="sym-1362235"></a>

## UHLODBuilder::BatchInstances

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBuilder.cpp, строка 169 · function

```
TArray<UActorComponent * > UHLODBuilder::BatchInstances(const TArray<UActorComponent * > & InSourceComponents,TFunctionRef<bool (const FBox &)> InFilterFunc)
```

AST · строки 169–298

```
171 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UHLODBuilderInstancing::Build)
173 Объявляет — TArray<UActorComponent*> HLODComponents;
175 Объявляет — TArray<UStaticMeshComponent*> SourceStaticMeshComponents;
176 Объявляет — TArray<UInstancedSkinnedMeshComponent*> SourceInstancedSkinnedMeshComponents;
177 Объявляет — TArray<UActorComponent*> FilteredOutComponents;
179 Перебор — for (UActorComponent* SourceComponent : InSourceComponents)
181   Если (UStaticMeshComponent* SourceStaticMeshComponent = Cast<UStaticMeshComponent>(SourceComponent))
183     Вызывает SourceStaticMeshComponents.Add(SourceStaticMeshComponent)
185   Иначе
185     Если (UInstancedSkinnedMeshComponent* SourceInstancedSkinnedMeshComponent = Cast<UInstancedSkinnedMeshComponent>(SourceComponent))
187       Вызывает SourceInstancedSkinnedMeshComponents.Add(SourceInstancedSkinnedMeshComponent)
189     Иначе
189       Если (SourceComponent)
191         Вызывает FilteredOutComponents.Add(SourceComponent)
196 Если (!FilteredOutComponents.IsEmpty())
198   Вызывает UE_LOGF(LogHLODBuilder, Warning, "UHLODBuilder::BatchInstances - Excluding %d unsupported components:", FilteredOutComponents.Num())
199   Перебор — for (UActorComponent* FilteredOutComponent : FilteredOutComponents)
201     Вызывает UE_LOGF(LogHLODBuilder, Warning, "    -> (%ls) %ls", *FilteredOutComponent->GetClass()->GetName(), *FilteredOutComponent->GetName())
205 Объявляет — auto IsAssetValidForInstancing = [](UActorComponent* InComponent, UObject* InObj) { const bool bPrivateAsset = InObj && !InObj->HasAnyFlags(RF_Public); const bool bTransientAsset = InObj && InObj->HasAnyFlags(RF_Transient); if (!InObj || bPrivateAsset || bTransientAsset) { UE_LOGF(LogHLODBuilder, Warning, "Instanced HLOD source component %ls points to a %ls mesh, ignoring.", *InComponent->GetPathName(), !InObj ? TEXT("null") : bPrivateAsset ? TEXT("private") : TEXT("transient")); return false; } return true; };
220 Объявляет — TSubclassOf<UHLODInstancedStaticMeshComponent> ComponentClass = UHLODBuilder::GetInstancedStaticMeshComponentClass();
223 Объявляет — TMap<uint32, FInstancedStaticMeshBatch> InstancesData;
224 Перебор — for (UStaticMeshComponent* SMC : SourceStaticMeshComponents)
226   Если (!IsAssetValidForInstancing(SMC, SMC->GetStaticMesh()))
228     Переходит к следующей итерации — continue;
231   Объявляет — TUniquePtr<FISMComponentDescriptor> ISMComponentDescriptor = ComponentClass->GetDefaultObject<UHLODInstancedStaticMeshComponent>()->AllocateISMComponentDescriptor();
232   Вызывает ISMComponentDescriptor->InitFrom(SMC, false)
234   Объявляет — FInstancedStaticMeshBatch& InstanceBatch = InstancesData.FindOrAdd(ISMComponentDescriptor->GetTypeHash());
235   Если (!InstanceBatch.ISMComponentDescriptor.IsValid())
237     Записывает в InstanceBatch.ISMComponentDescriptor значение MoveTemp(ISMComponentDescriptor)
240   Вызывает InstanceBatch.ISMComponentBatcher.Add(SMC, InFilterFunc)
244 Перебор — for (auto& Entry : InstancesData)
246   Объявляет — FInstancedStaticMeshBatch& InstanceBatch = Entry.Value;
247   Если (InstanceBatch.ISMComponentBatcher.GetNumInstances() > 0)
249     Объявляет — UHLODInstancedStaticMeshComponent* ISMComponent = CastChecked<UHLODInstancedStaticMeshComponent>(InstanceBatch.ISMComponentDescriptor->CreateComponent(GetTransientPackage()));
250     Вызывает InstanceBatch.ISMComponentBatcher.InitComponent(ISMComponent)
252     Вызывает ISMComponent->SetSourceComponentsToInstancesMap(InstanceBatch.ISMComponentBatcher.GetComponentsToInstancesMap())
254     Вызывает HLODComponents.Add(ISMComponent)
256 Операция — ;
261 Объявляет — TSubclassOf<UHLODInstancedSkinnedMeshComponent> ComponentClass = UHLODBuilder::GetInstancedSkinnedMeshComponentClass();
264 Объявляет — TMap<uint32, FInstancedSkinnedMeshBatch> InstancesData;
265 Перебор — for (UInstancedSkinnedMeshComponent* ISKMC : SourceInstancedSkinnedMeshComponents)
267   Если (!IsAssetValidForInstancing(ISKMC, ISKMC->GetSkinnedAsset()))
269     Переходит к следующей итерации — continue;
272   Объявляет — TUniquePtr<FSkinnedMeshComponentDescriptor> ISMComponentDescriptor = ComponentClass->GetDefaultObject<UHLODInstancedSkinnedMeshComponent>()->AllocateISMComponentDescriptor();
273   Вызывает ISMComponentDescriptor->InitFrom(ISKMC, false)
275   Объявляет — FInstancedSkinnedMeshBatch& InstanceBatch = InstancesData.FindOrAdd(ISMComponentDescriptor->GetTypeHash());
276   Если (!InstanceBatch.ISMComponentDescriptor.IsValid())
278     Записывает в InstanceBatch.ISMComponentDescriptor значение MoveTemp(ISMComponentDescriptor)
281   Вызывает InstanceBatch.ISMComponentBatcher.Add(ISKMC, InFilterFunc)
285 Перебор — for (auto& Entry : InstancesData)
287   Объявляет — const FInstancedSkinnedMeshBatch& InstanceBatch = Entry.Value;
288   Если (InstanceBatch.ISMComponentBatcher.GetNumInstances() > 0)
290     Объявляет — UInstancedSkinnedMeshComponent* ISMComponent = InstanceBatch.ISMComponentDescriptor->CreateComponent(GetTransientPackage());
291     Вызывает InstanceBatch.ISMComponentBatcher.InitComponent(ISMComponent)
292     Вызывает HLODComponents.Add(ISMComponent)
294 Операция — ;
297 Возвращает HLODComponents
```

<a id="sym-1362236"></a>

## UHLODBuilder::BatchInstances::__anonb4da226d0302

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBuilder.cpp, строка 206 · function

```
UHLODBuilder::BatchInstances::__anonb4da226d0302(UActorComponent* InComponent, UObject* InObj)
```

Лямбда AST · строки 206–216

```
205 Захват лямбды — []
207 Объявляет — const bool bPrivateAsset = InObj && !InObj->HasAnyFlags(RF_Public);
208 Объявляет — const bool bTransientAsset = InObj && InObj->HasAnyFlags(RF_Transient);
209 Если (!InObj || bPrivateAsset || bTransientAsset)
211   Вызывает UE_LOGF(LogHLODBuilder, Warning, "Instanced HLOD source component %ls points to a %ls mesh, ignoring.", *InComponent->GetPathName(), !InObj ? TEXT("null") : bPrivateAsset ? TEXT("private") : TEXT("transient"))
212   Возвращает false
215 Возвращает true
```

<a id="sym-1362237"></a>

## ShouldBatchComponent

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBuilder.cpp, строка 300 · function

```
bool ShouldBatchComponent(UActorComponent * ActorComponent)
```

AST · строки 300–330

```
302 Объявляет — bool bShouldBatch = false;
304 Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(ActorComponent))
306   Выбор ветви — switch (PrimitiveComponent->HLODBatchingPolicy)
308     Ветка EHLODBatchingPolicy::None
309       Выходит из ближайшего цикла или switch — break;
310     Ветка EHLODBatchingPolicy::Instancing
311       Записывает в bShouldBatch значение true
312       Выходит из ближайшего цикла или switch — break;
313     Ветка EHLODBatchingPolicy::MeshSection
315       Записывает в bShouldBatch значение true
316       Объявляет — FString LogDetails = FString::Printf(TEXT("%s %s (from actor %s)"), *PrimitiveComponent->GetClass()->GetName(), *ActorComponent->GetName(), *ActorComponent->GetOwner()->GetActorLabel());
317       Если (UStaticMeshComponent* SMComponent = Cast<UStaticMeshComponent>(PrimitiveComponent))
319         Обновляет LogDetails операцией += с FString::Printf(TEXT(" using static mesh %s"), SMComponent->GetStaticMesh() ? *SMComponent->GetStaticMesh()->GetName() : TEXT("<null>"))
321       Вызывает UE_LOGF(LogHLODBuilder, Display, "EHLODBatchingPolicy::MeshSection is not yet supported by the HLOD builder, falling back to EHLODBatchingPolicy::Instancing for %ls.", *LogDetails)
322       Выходит из ближайшего цикла или switch — break;
324     Ветка default
325       Вызывает checkNoEntry()
329 Возвращает bShouldBatch
```

<a id="sym-1362238"></a>

## UHLODBuilder::Build

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBuilder.cpp, строка 332 · function

```
FHLODBuildResult UHLODBuilder::Build(const FHLODBuildContext & InHLODBuildContext) const
```

AST · строки 332–421

```
335 Объявляет — TArray<UActorComponent*> InputComponents;
336 Объявляет — TArray<UActorComponent*> ComponentsToBatch;
338 Если (!ShouldIgnoreBatchingPolicy())
340   Перебор — for (UActorComponent* SourceComponent : InHLODBuildContext.SourceComponents)
342     Если (ShouldBatchComponent(SourceComponent))
344       Вызывает ComponentsToBatch.Add(SourceComponent)
346     Иначе
348       Вызывает InputComponents.Add(SourceComponent)
352 Иначе
354   Записывает в InputComponents значение InHLODBuildContext.SourceComponents
357 Объявляет — TMap<TSubclassOf<UHLODBuilder>, TArray<UActorComponent*>> HLODBuildersForComponents;
360 Перебор — for (UActorComponent* SourceComponent : InputComponents)
362   Объявляет — TSubclassOf<UHLODBuilder> HLODBuilderClass = SourceComponent->GetCustomHLODBuilderClass();
363   Вызывает HLODBuildersForComponents.FindOrAdd(HLODBuilderClass).Add(SourceComponent)
366 Объявляет — FHLODBuildResult BuildResult;
368 Объявляет — auto AddReferencedAssetsToStats = [&BuildResult](FName HLODBuilderClassName, TArray<UActorComponent*> InSourceComponents) { FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry"); IAssetRegistry& AssetRegistry = AssetRegistryModule.Get(); const FTopLevelAssetPath StaticMeshAssetClassPath(UStaticMesh::StaticClass()); FHLODBuildInputReferencedAssets& ReferencedAssetsStats = BuildResult.InputStats.BuildersReferencedAssets.FindOrAdd(HLODBuilderClassName); for (UActorComponent* SourceComponent : InSourceComponents) { // At the moment we only care about static meshes for our stats if (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(SourceComponent)) { FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(StaticMeshComponent->GetStaticMesh())); if (AssetData.IsUAsset()) { if (AssetData.AssetClassPath == StaticMeshAssetClassPath) { FTopLevelAssetPath StaticMeshAssetPath(AssetData.PackageName, AssetData.AssetName); ReferencedAssetsStats.StaticMeshes.FindOrAdd(StaticMeshAssetPath)++; } } } } };
396 Объявляет — TArray<UActorComponent*> HLODComponents;
397 Перебор — for (const auto& HLODBuilderPair : HLODBuildersForComponents)
400   Объявляет — const UHLODBuilder* HLODBuilder = HLODBuilderPair.Key ? HLODBuilderPair.Key->GetDefaultObject<UHLODBuilder>() : this;
401   Объявляет — const TArray<UActorComponent*>& SourceComponents = HLODBuilderPair.Value;
403   Вызывает AddReferencedAssetsToStats(HLODBuilder->GetClass()->GetFName(), SourceComponents)
405   Объявляет — TArray<UActorComponent*> NewComponents = HLODBuilder->Build(InHLODBuildContext, SourceComponents);
406   Вызывает BuildResult.HLODComponents.Append(NewComponents)
410 Если (!ComponentsToBatch.IsEmpty())
412   Объявляет — FName HLODBuilderInstancingClassName("HLODBuilderInstancing");
413   Вызывает AddReferencedAssetsToStats(HLODBuilderInstancingClassName, ComponentsToBatch)
414   Вызывает BuildResult.HLODComponents.Append(BatchInstances(ComponentsToBatch))
418 Вызывает BuildResult.HLODComponents.RemoveSwap(nullptr)
420 Возвращает BuildResult
```

<a id="sym-1362239"></a>

## UHLODBuilder::Build::__anonb4da226d0402

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODBuilder.cpp, строка 369 · function

```
UHLODBuilder::Build::__anonb4da226d0402(FName HLODBuilderClassName, TArray<UActorComponent*> InSourceComponents)
```

Лямбда AST · строки 369–393

```
368 Захват лямбды — [&BuildResult]
370 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
371 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
373 Объявляет — const FTopLevelAssetPath StaticMeshAssetClassPath(UStaticMesh::StaticClass());
375 Объявляет — FHLODBuildInputReferencedAssets& ReferencedAssetsStats = BuildResult.InputStats.BuildersReferencedAssets.FindOrAdd(HLODBuilderClassName);
377 Перебор — for (UActorComponent* SourceComponent : InSourceComponents)
380   Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(SourceComponent))
382     Объявляет — FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(StaticMeshComponent->GetStaticMesh()));
383     Если (AssetData.IsUAsset())
385       Если (AssetData.AssetClassPath == StaticMeshAssetClassPath)
387         Объявляет — FTopLevelAssetPath StaticMeshAssetPath(AssetData.PackageName, AssetData.AssetName);
388         Операция — ReferencedAssetsStats.StaticMeshes.FindOrAdd(StaticMeshAssetPath)++
```

<a id="sym-1362240"></a>

## UE::HLOD::CreationFilter::HasAnyActiveFilters

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODCreationFilter.cpp, строка 10 · function

```
bool UE::HLOD::CreationFilter::HasAnyActiveFilters(const TArray<TSharedPtr<IHLODCreationFilter>> & InFilters)
```

AST · строки 10–16

```
12 Возвращает Algo::AnyOf(InFilters, [](const TSharedPtr<IHLODCreationFilter>& Filter) { return (Filter.IsValid() && Filter->IsActive()); })
```

<a id="sym-1362241"></a>

## UE::HLOD::CreationFilter::HasAnyActiveFilters::__anon07e235e10102

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODCreationFilter.cpp, строка 13 · function

```
UE::HLOD::CreationFilter::HasAnyActiveFilters::__anon07e235e10102(const TSharedPtr<IHLODCreationFilter>& Filter)
```

Лямбда AST · строки 13–15

```
12 Захват лямбды — []
14 Возвращает (Filter.IsValid() && Filter->IsActive())
```

<a id="sym-1362242"></a>

## UE::HLOD::CreationFilter::PassesFilters

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODCreationFilter.cpp, строка 18 · function

```
bool UE::HLOD::CreationFilter::PassesFilters(const TArray<TSharedPtr<IHLODCreationFilter>> & InFilters,const FHLODCreationFilterContext & InFilterContext)
```

AST · строки 18–24

```
20 Возвращает Algo::AllOf(InFilters, [&InFilterContext](const TSharedPtr<IHLODCreationFilter>& Filter) { return (Filter.IsValid() == false || Filter->PassesFilter(InFilterContext)); })
```

<a id="sym-1362243"></a>

## UE::HLOD::CreationFilter::PassesFilters::__anon07e235e10202

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODCreationFilter.cpp, строка 21 · function

```
UE::HLOD::CreationFilter::PassesFilters::__anon07e235e10202(const TSharedPtr<IHLODCreationFilter>& Filter)
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — [&InFilterContext]
22 Возвращает (Filter.IsValid() == false || Filter->PassesFilter(InFilterContext))
```

<a id="sym-1362244"></a>

## FHLODCreationVolumeFilter::FHLODCreationVolumeFilter

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODCreationFilter.cpp, строка 27 · function

```
FHLODCreationVolumeFilter::FHLODCreationVolumeFilter(TArray<FBox> && InFilterVolumes)
```

AST · строки 27–30

```
28 Инициализирует — : FilterVolumes(MoveTemp(InFilterVolumes))
29 Пустое тело функции.
```

<a id="sym-1362245"></a>

## FHLODCreationVolumeFilter::IsActive

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODCreationFilter.cpp, строка 32 · function

```
bool FHLODCreationVolumeFilter::IsActive() const
```

AST · строки 32–35

```
34 Возвращает !FilterVolumes.IsEmpty()
```

<a id="sym-1362246"></a>

## FHLODCreationVolumeFilter::PassesFilter

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODCreationFilter.cpp, строка 37 · function

```
bool FHLODCreationVolumeFilter::PassesFilter(const FHLODCreationFilterContext & InFilterContext) const
```

AST · строки 37–49

```
39 Если (InFilterContext.Bounds.IsSet() == false)
41   Возвращает false
44 Объявляет — const FBox& Bounds = InFilterContext.Bounds.GetValue();
45 Возвращает (IsActive() == false || Algo::AnyOf(FilterVolumes, [&Bounds](const FBox& FilterVolume) { return FilterVolume.Intersect(Bounds); }))
```

<a id="sym-1362247"></a>

## FHLODCreationVolumeFilter::PassesFilter::__anon07e235e10302

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODCreationFilter.cpp, строка 46 · function

```
FHLODCreationVolumeFilter::PassesFilter::__anon07e235e10302(const FBox& FilterVolume)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [&Bounds]
47 Возвращает FilterVolume.Intersect(Bounds)
```

<a id="sym-1362248"></a>

## __anon529baeda0111::GetActorRuntimeCell

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODDestruction.cpp, строка 17 · function

```
const UWorldPartitionRuntimeCell * __anon529baeda0111::GetActorRuntimeCell(AActor * InActor)
```

AST · строки 17–22

```
19 Объявляет — const ULevel* ActorLevel = InActor->GetLevel();
20 Объявляет — const ULevelStreaming* LevelStreaming = FLevelUtils::FindStreamingLevel(ActorLevel);
21 Возвращает LevelStreaming ? Cast<UWorldPartitionRuntimeCell>(LevelStreaming->GetWorldPartitionCell()) : nullptr
```

<a id="sym-1362249"></a>

## __anon529baeda0111::ResolveHLODDestructionTagForActor

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODDestruction.cpp, строка 24 · function

```
FWorldPartitionHLODDestructionTag __anon529baeda0111::ResolveHLODDestructionTagForActor(AActor * InActor)
```

AST · строки 24–64

```
26 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ResolveHLODDestructionTagForActor)
28 Объявляет — const UWorldPartitionRuntimeCell* RuntimeCell = GetActorRuntimeCell(InActor);
30 Объявляет — const FName ActorFName = InActor->GetFName();
32 Объявляет — FWorldPartitionHLODDestructionTag HLODDestructionTag;
34 Если (RuntimeCell)
36   Перебор — for (IWorldPartitionHLODObject* HLODObject : InActor->GetWorld()->GetSubsystem<UWorldPartitionHLODRuntimeSubsystem>()->GetHLODObjectsForCell(RuntimeCell))
39     Если (AWorldPartitionHLOD* HLODActor = Cast<AWorldPartitionHLOD>(HLODObject->GetUObject()))
41       Перебор — for (UActorComponent* ActorComponent : HLODActor->GetComponents())
43         Если (UWorldPartitionDestructibleHLODComponent* DestructibleHLODComponent = Cast<UWorldPartitionDestructibleHLODComponent>(ActorComponent))
45           Объявляет — int32 ActorIdx = DestructibleHLODComponent->GetDestructibleActors().IndexOfByKey(ActorFName);
46           Если (ActorIdx != INDEX_NONE)
48             Записывает в HLODDestructionTag.ActorIndex значение ActorIdx
49             Записывает в HLODDestructionTag.HLODDestructionComponent значение DestructibleHLODComponent
50             Выходит из ближайшего цикла или switch — break;
56     Если (HLODDestructionTag.IsValid())
58       Выходит из ближайшего цикла или switch — break;
63 Возвращает HLODDestructionTag
```

<a id="sym-1362250"></a>

## __anon529baeda0111::GetDestructionTagForActor

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODDestruction.cpp, строка 66 · function

```
FWorldPartitionHLODDestructionTag __anon529baeda0111::GetDestructionTagForActor(AActor * SourceActor)
```

AST · строки 66–75

```
68 Объявляет — FWorldPartitionHLODDestructionTag Tag = IWorldPartitionDestructibleInHLODInterface::Execute_GetHLODDestructionTag(SourceActor);
69 Если (!Tag.IsValid())
71   Записывает в Tag значение ResolveHLODDestructionTagForActor(SourceActor)
72   Вызывает IWorldPartitionDestructibleInHLODInterface::Execute_SetHLODDestructionTag(SourceActor, Tag)
74 Возвращает Tag
```

<a id="sym-1362251"></a>

## UWorldPartitionDestructibleInHLODSupportLibrary::DestroyInHLOD

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODDestruction.cpp, строка 78 · function

```
void UWorldPartitionDestructibleInHLODSupportLibrary::DestroyInHLOD(const TScriptInterface<IWorldPartitionDestructibleInHLODInterface> & DestructibleInHLOD)
```

AST · строки 78–93

```
80 Объявляет — AActor* SourceActor = CastChecked<AActor>(DestructibleInHLOD.GetObject());
82 Если (UWorld* World = SourceActor->GetWorld())
84   Если (World->IsGameWorld() && SourceActor->HasAuthority())
86     Объявляет — FWorldPartitionHLODDestructionTag Tag = GetDestructionTagForActor(SourceActor);
87     Если (Tag.IsValid())
89       Вызывает Tag.HLODDestructionComponent->DestroyActor(Tag.ActorIndex)
```

<a id="sym-1362252"></a>

## UWorldPartitionDestructibleInHLODSupportLibrary::DamageInHLOD

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODDestruction.cpp, строка 95 · function

```
void UWorldPartitionDestructibleInHLODSupportLibrary::DamageInHLOD(const TScriptInterface<IWorldPartitionDestructibleInHLODInterface> & DestructibleInHLOD,float DamagePercent)
```

AST · строки 95–110

```
97 Объявляет — AActor* SourceActor = CastChecked<AActor>(DestructibleInHLOD.GetObject());
99 Если (UWorld* World = SourceActor->GetWorld())
101   Если (World->IsGameWorld() && SourceActor->HasAuthority())
103     Объявляет — FWorldPartitionHLODDestructionTag Tag = GetDestructionTagForActor(SourceActor);
104     Если (Tag.IsValid())
106       Вызывает Tag.HLODDestructionComponent->DamageActor(Tag.ActorIndex, DamagePercent)
```

<a id="sym-1362253"></a>

## GetReportObjectKey

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 21 · function

```
FString GetReportObjectKey(const UObject * InObject)
```

AST · строки 21–51

```
23 Объявляет — FString ObjectKey;
25 Если (const UMaterialInstanceDynamic* MaterialInstanceDynamic = Cast<const UMaterialInstanceDynamic>(InObject))
27   Объявляет — uint32 HashValue = UHLODProxy::GetCRC(const_cast<UMaterialInstanceDynamic*>(MaterialInstanceDynamic));
29   Объявляет — TArray<UTexture*> Textures;
30   Объявляет — TArray<uint32> TexturesHashes;
31   Вызывает MaterialInstanceDynamic->GetUsedTextures(Textures)
32   Перебор — for (UTexture* Texture : Textures)
34     Вызывает TexturesHashes.Add(UHLODProxy::GetCRC(Texture))
36   Вызывает TexturesHashes.Sort()
37   Перебор — for (uint32 TextureHash : TexturesHashes)
39     Записывает в HashValue значение HashCombine(HashValue, TextureHash)
42   Записывает в ObjectKey значение FString::Printf(TEXT("%s (MID Key=%08X)"), *MaterialInstanceDynamic->Parent->GetPathName(), HashValue)
44 Иначе
46   Объявляет — UObject* StopOuter = InObject->IsA<UActorComponent>() ? InObject->GetTypedOuter<ULevel>() : nullptr;
47   Записывает в ObjectKey значение InObject->GetPathName(StopOuter)
50 Возвращает ObjectKey
```

<a id="sym-1362254"></a>

## FHLODHashBuilder::PushObjectContext

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 53 · function

```
void FHLODHashBuilder::PushObjectContext(const UObject * InObjectContext)
```

AST · строки 53–56

```
55 Вызывает ObjectContextStack.Push(InObjectContext->GetClass()->GetName() + TEXT(" ") + GetReportObjectKey(InObjectContext))
```

<a id="sym-1362255"></a>

## FHLODHashBuilder::PopObjectContext

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 58 · function

```
void FHLODHashBuilder::PopObjectContext()
```

AST · строки 58–63

```
60 Вызывает check(!ObjectContextStack.IsEmpty())
61 Записывает в ObjectsHashes.FindOrAdd(ObjectContextStack.Top()).Hash значение GetCrc()
62 Вызывает ObjectContextStack.Pop()
```

<a id="sym-1362256"></a>

## FHLODHashBuilder::operator <<

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 65 · function

```
FArchive & FHLODHashBuilder::operator <<(FTransform InTransform)
```

Границы Ctags · строки 65–69

```
67 Операция — *this << TransformUtilities::GetRoundedTransformCRC32(InTransform)
68 Возвращает *this
```

<a id="sym-1362257"></a>

## FHLODHashBuilder::AddAssetReference

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 71 · function

```
uint32 FHLODHashBuilder::AddAssetReference(UObject * Asset,TFunctionRef<uint32 ()> GetHashFunc)
```

AST · строки 71–90

```
73 Вызывает check(Asset != nullptr)
75 Объявляет — FName AssetName(GetReportObjectKey(Asset));
77 Объявляет — FAssetHash& AssetHash = AssetsHashes.FindOrAdd(AssetName);
78 Если (AssetHash.Hash == 0)
80   Записывает в AssetHash.Hash значение GetHashFunc()
81   Записывает в AssetHash.AssetType значение Asset->GetClass()->GetFName()
84 Если (!ObjectContextStack.IsEmpty())
86   Вызывает ObjectsHashes.FindOrAdd(ObjectContextStack.Top()).ReferencedAssets.Add(AssetName)
89 Возвращает AssetHash.Hash
```

<a id="sym-1362258"></a>

## FHLODHashBuilder::operator <<

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 92 · function

```
FArchive & FHLODHashBuilder::operator <<(UObject * & InObject)
```

Границы Ctags · строки 92–138

```
94 Если (UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(InObject))
96   Операция — *this << AddAssetReference(MaterialInterface, [MaterialInterface]() { return UHLODProxy::GetCRC(MaterialInterface); })
98   Объявляет — FHLODHashScope HashScopeMaterial(*this, MaterialInterface);
101   Объявляет — UMaterialInterface* Parent = Cast<UMaterialInstance>(MaterialInterface) ? Cast<UMaterialInstance>(MaterialInterface)->Parent : nullptr;
102   Цикл с условием — while (Parent)
104     Вызывает AddAssetReference(Parent, [Parent]() { return UHLODProxy::GetCRC(Parent); })
105     Записывает в Parent значение Cast<UMaterialInstance>(Parent) ? Cast<UMaterialInstance>(Parent)->Parent : nullptr
109   Объявляет — TArray<UTexture*> Textures;
110   Вызывает MaterialInterface->GetUsedTextures(Textures)
111   Операция — *this << Textures
113   Если (UMaterialInterface* NaniteOverride = MaterialInterface->GetNaniteOverride())
115     Операция — *this << AddAssetReference(NaniteOverride, [NaniteOverride]() { return UHLODProxy::GetCRC(NaniteOverride); })
117     Объявляет — FHLODHashScope HashScopeNaniteMaterial(*this, NaniteOverride);
119     Вызывает Textures.Reset()
120     Вызывает NaniteOverride->GetUsedTextures(Textures)
121     Операция — *this << Textures
124 Иначе
124   Если (UTexture* Texture = Cast<UTexture>(InObject))
126     Операция — *this << AddAssetReference(Texture, [Texture]() { return UHLODProxy::GetCRC(Texture); })
128   Иначе
128     Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(InObject))
130       Операция — *this << AddAssetReference(StaticMesh, [StaticMesh]() { return UHLODProxy::GetCRC(StaticMesh); })
132     Иначе
134       Вызывает FArchive::operator<<(InObject)
137 Возвращает *this
```

<a id="sym-1362259"></a>

## FHLODHashBuilder::operator <<::__anon66dbbd910102

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 96 · function

```
FHLODHashBuilder::operator <<::__anon66dbbd910102()
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — [MaterialInterface]
96 Возвращает UHLODProxy::GetCRC(MaterialInterface)
```

<a id="sym-1362260"></a>

## FHLODHashBuilder::operator <<::__anon66dbbd910202

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 104 · function

```
FHLODHashBuilder::operator <<::__anon66dbbd910202()
```

Лямбда AST · строки 104–104

```
104 Захват лямбды — [Parent]
104 Возвращает UHLODProxy::GetCRC(Parent)
```

<a id="sym-1362261"></a>

## FHLODHashBuilder::operator <<::__anon66dbbd910302

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 115 · function

```
FHLODHashBuilder::operator <<::__anon66dbbd910302()
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — [NaniteOverride]
115 Возвращает UHLODProxy::GetCRC(NaniteOverride)
```

<a id="sym-1362262"></a>

## FHLODHashBuilder::operator <<::__anon66dbbd910402

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 126 · function

```
FHLODHashBuilder::operator <<::__anon66dbbd910402()
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [Texture]
126 Возвращает UHLODProxy::GetCRC(Texture)
```

<a id="sym-1362263"></a>

## FHLODHashBuilder::operator <<::__anon66dbbd910502

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 130 · function

```
FHLODHashBuilder::operator <<::__anon66dbbd910502()
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — [StaticMesh]
130 Возвращает UHLODProxy::GetCRC(StaticMesh)
```

<a id="sym-1362264"></a>

## FHLODHashBuilder::operator <<

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 140 · function

```
FArchive & FHLODHashBuilder::operator <<(UMaterialInterface * InMaterialInterface)
```

Границы Ctags · строки 140–144

```
142 Объявляет — UObject* Object = InMaterialInterface;
143 Возвращает *this << Object
```

<a id="sym-1362265"></a>

## FHLODHashBuilder::operator <<

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 146 · function

```
FArchive & FHLODHashBuilder::operator <<(UTexture * InTexture)
```

Границы Ctags · строки 146–150

```
148 Объявляет — UObject* Object = InTexture;
149 Возвращает *this << Object
```

<a id="sym-1362266"></a>

## FHLODHashBuilder::operator <<

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 152 · function

```
FArchive & FHLODHashBuilder::operator <<(UStaticMesh * InStaticMesh)
```

Границы Ctags · строки 152–156

```
154 Объявляет — UObject* Object = InStaticMesh;
155 Возвращает *this << Object
```

<a id="sym-1362267"></a>

## FHLODHashBuilder::operator <<

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 158 · function

```
FArchive & FHLODHashBuilder::operator <<(USkinnedAsset * InSkinnedAsset)
```

Границы Ctags · строки 158–162

```
160 Объявляет — UObject* Object = InSkinnedAsset;
161 Возвращает *this << Object
```

<a id="sym-1362268"></a>

## GetTypePrefixFromClassName

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 164 · function

```
FString GetTypePrefixFromClassName(const FName & ClassFName)
```

AST · строки 164–175

```
166 Объявляет — const FString C = ClassFName.ToString();
167 Если (C.Contains(TEXT("MaterialInstanceDynamic")))
167   Возвращает TEXT("MID")
168 Если (C.Contains(TEXT("MaterialInstanceConstant")))
168   Возвращает TEXT("MIC")
169 Если (C.Contains(TEXT("MaterialInstance")))
169   Возвращает TEXT("MI")
170 Если (C.Contains(TEXT("Material")))
170   Возвращает TEXT("MAT")
171 Если (C.Contains(TEXT("Texture")))
171   Возвращает TEXT("TEX")
172 Если (C.Contains(TEXT("StaticMesh")))
172   Возвращает TEXT("SM")
173 Если (C.Contains(TEXT("SkeletalMesh")) || C.Contains(TEXT("Skinned")))
173   Возвращает TEXT("SK")
174 Возвращает TEXT("OBJ")
```

<a id="sym-1362269"></a>

## StablePathId16

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 177 · function

```
uint16 StablePathId16(const FName & AssetPath)
```

AST · строки 177–183

```
179 Объявляет — FString Norm = AssetPath.ToString();
180 Вызывает Norm.ToLowerInline()
181 Вызывает Norm.ReplaceInline(TEXT("\\"), TEXT("/"), ESearchCase::CaseSensitive)
182 Возвращает static_cast<uint16>(FCrc::StrCrc32(*Norm) & 0xFFFF)
```

<a id="sym-1362270"></a>

## MakeTypeAwareLabel16

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 186 · function

```
FString MakeTypeAwareLabel16(const FString & TypePrefix,uint16 Id16)
```

AST · строки 186–189

```
188 Возвращает FString::Printf(TEXT("@%s-%04X"), *TypePrefix, Id16)
```

<a id="sym-1362271"></a>

## FHLODHashBuilder::BuildHashReport

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 191 · function

```
FString FHLODHashBuilder::BuildHashReport() const
```

AST · строки 191–344

```
193 Объявляет — FString Out;
194 Объявляет — static constexpr int32 ReserveSize = 64 * 1024;
195 Вызывает Out.Reserve(ReserveSize)
198 Объявляет — TArray<FName> SortedAssetNames;
199 Вызывает SortedAssetNames.Reserve(AssetsHashes.Num())
200 Вызывает AssetsHashes.GenerateKeyArray(SortedAssetNames)
201 Вызывает SortedAssetNames.Sort([](const FName& A, const FName& B) { return A.ToString().Compare(B.ToString(), ESearchCase::IgnoreCase) < 0; })
207 Объявляет — TMap<FName, FString> AssetLabels;
208 Объявляет — TSet<FString> UsedLabels;
209 Вызывает AssetLabels.Reserve(SortedAssetNames.Num())
210 Вызывает UsedLabels.Reserve(SortedAssetNames.Num())
212 Перебор — for (const FName& AssetName : SortedAssetNames)
214   Объявляет — const FAssetHash* Entry = AssetsHashes.Find(AssetName);
215   Объявляет — const FName AssetType = Entry ? Entry->AssetType : NAME_None;
217   Объявляет — const FString Prefix = GetTypePrefixFromClassName(AssetType);
218   Объявляет — uint16 Id16 = StablePathId16(AssetName);
222   Объявляет — FString Token;
223   Цикл — for (uint32 Attempt = 0; Attempt < 65536u; ++Attempt)
225     Записывает в Token значение MakeTypeAwareLabel16(Prefix, Id16)
226     Если (!UsedLabels.Contains(Token))
228       Вызывает UsedLabels.Add(Token)
229       Выходит из ближайшего цикла или switch — break;
231     Записывает в Id16 значение static_cast<uint16>(Id16 + 1)
234   Вызывает AssetLabels.Add(AssetName, Token)
237 Обновляет Out операцией += с TEXT("## Global Fields ##\n")
238 Перебор — for (const TTuple<FName, FString>& Field : GlobalFields)
240   Обновляет Out операцией += с FString::Printf(TEXT("\n    * %s: %s"), *Field.Key.ToString(), *Field.Value)
243 Обновляет Out операцией += с TEXT("\n\n## Referenced Assets ##\n")
247 Объявляет — TSet<FString> SuppressedObjectKeys;
248 Вызывает SuppressedObjectKeys.Reserve(SortedAssetNames.Num())
251 Объявляет — auto GetReferencesString = [&AssetLabels](const FObjectHash& ObjectHashes) { TArray<FString> Labels; Labels.Reserve(ObjectHashes.ReferencedAssets.Num()); for (const FName& RefAssetName : ObjectHashes.ReferencedAssets) { if (const FString* Label = AssetLabels.Find(RefAssetName)) { Labels.Add(*Label); } } Labels.Sort([](const FString& A, const FString& B) { return A.Compare(B, ESearchCase::CaseSensitive) < 0; }); FString RefsStr; for (int32 i = 0; i < Labels.Num(); ++i) { if (i > 0) { RefsStr += TEXT(" "); } RefsStr += Labels[i]; } return RefsStr; };
280 Перебор — for (const FName& AssetName : SortedAssetNames)
282   Объявляет — const FAssetHash* AssetEntry = AssetsHashes.Find(AssetName);
283   Объявляет — const uint32 Hash = AssetEntry ? AssetEntry->Hash : 0u;
284   Объявляет — const FName Type = AssetEntry ? AssetEntry->AssetType : NAME_None;
285   Объявляет — const FString& Label = AssetLabels.FindChecked(AssetName);
287   Объявляет — FString RefsStr;
288   Объявляет — const FString ContextKey = Type.ToString() + TEXT(" ") + AssetName.ToString();
289   Если (const FObjectHash* ContextObj = ObjectsHashes.Find(ContextKey))
291     Если (!ContextObj->ReferencedAssets.IsEmpty())
293       Записывает в RefsStr значение TEXT(", References=") + GetReferencesString(*ContextObj)
295     Вызывает SuppressedObjectKeys.Add(ContextKey)
298   Обновляет Out операцией += с FString::Printf(TEXT("%s: %s %s (Hash=%08X%s)\n"), *Label, *Type.ToString(), *AssetName.ToString(), Hash, *RefsStr)
307 Объявляет — TArray<FString> SortedObjectPaths;
308 Вызывает SortedObjectPaths.Reserve(ObjectsHashes.Num())
309 Вызывает ObjectsHashes.GenerateKeyArray(SortedObjectPaths)
310 Вызывает SortedObjectPaths.Sort([](const FString& A, const FString& B) { return A.Compare(B, ESearchCase::IgnoreCase) < 0; })
315 Обновляет Out операцией += с TEXT("\n## Source Components ##\n")
317 Перебор — for (const FString& ObjPath : SortedObjectPaths)
319   Если (SuppressedObjectKeys.Contains(ObjPath))
321     Переходит к следующей итерации — continue;
324   Объявляет — const FObjectHash& ObjectHash = ObjectsHashes.FindChecked(ObjPath);
326   Обновляет Out операцией += с FString::Printf(TEXT("%s (Hash=%08X)\n"), *ObjPath, ObjectHash.Hash)
328   Перебор — for (const TTuple<FName, FString>& Field : ObjectHash.Fields)
330     Обновляет Out операцией += с FString::Printf(TEXT("    * %s: %s\n"), *Field.Key.ToString(), *Field.Value)
333   Если (!ObjectHash.ReferencedAssets.IsEmpty())
335     Обновляет Out операцией += с TEXT("    * References: ")
336     Обновляет Out операцией += с GetReferencesString(ObjectHash)
337     Обновляет Out операцией += с TEXT("\n")
340   Обновляет Out операцией += с TEXT("\n")
343 Возвращает Out
```

<a id="sym-1362272"></a>

## FHLODHashBuilder::BuildHashReport::__anon66dbbd910602

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 202 · function

```
FHLODHashBuilder::BuildHashReport::__anon66dbbd910602(const FName& A, const FName& B)
```

Лямбда AST · строки 202–204

```
201 Захват лямбды — []
203 Возвращает A.ToString().Compare(B.ToString(), ESearchCase::IgnoreCase) < 0
```

<a id="sym-1362273"></a>

## FHLODHashBuilder::BuildHashReport::__anon66dbbd910702

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 252 · function

```
FHLODHashBuilder::BuildHashReport::__anon66dbbd910702(const FObjectHash& ObjectHashes)
```

Лямбда AST · строки 252–277

```
251 Захват лямбды — [&AssetLabels]
253 Объявляет — TArray<FString> Labels;
254 Вызывает Labels.Reserve(ObjectHashes.ReferencedAssets.Num())
255 Перебор — for (const FName& RefAssetName : ObjectHashes.ReferencedAssets)
257   Если (const FString* Label = AssetLabels.Find(RefAssetName))
259     Вызывает Labels.Add(*Label)
262 Вызывает Labels.Sort([](const FString& A, const FString& B) { return A.Compare(B, ESearchCase::CaseSensitive) < 0; })
267 Объявляет — FString RefsStr;
268 Цикл — for (int32 i = 0; i < Labels.Num(); ++i)
270   Если (i > 0)
272     Обновляет RefsStr операцией += с TEXT(" ")
274   Обновляет RefsStr операцией += с Labels[i]
276 Возвращает RefsStr
```

<a id="sym-1362274"></a>

## FHLODHashBuilder::BuildHashReport::__anon66dbbd910702::__anon66dbbd910802

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 263 · function

```
FHLODHashBuilder::BuildHashReport::__anon66dbbd910702::__anon66dbbd910802(const FString& A, const FString& B)
```

Лямбда AST · строки 263–265

```
262 Захват лямбды — []
264 Возвращает A.Compare(B, ESearchCase::CaseSensitive) < 0
```

<a id="sym-1362275"></a>

## FHLODHashBuilder::BuildHashReport::__anon66dbbd910902

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODHashBuilder.cpp, строка 311 · function

```
FHLODHashBuilder::BuildHashReport::__anon66dbbd910902(const FString& A, const FString& B)
```

Лямбда AST · строки 311–313

```
310 Захват лямбды — []
312 Возвращает A.Compare(B, ESearchCase::IgnoreCase) < 0
```

<a id="sym-1362276"></a>

## UHLODInstancedSkinnedMeshComponent::UHLODInstancedSkinnedMeshComponent

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODInstancedSkinnedMeshComponent.cpp, строка 10 · function

```
UHLODInstancedSkinnedMeshComponent::UHLODInstancedSkinnedMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-1362277"></a>

## UHLODInstancedSkinnedMeshComponent::AllocateISMComponentDescriptor

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODInstancedSkinnedMeshComponent.cpp, строка 17 · function

```
TUniquePtr<FSkinnedMeshComponentDescriptor> UHLODInstancedSkinnedMeshComponent::AllocateISMComponentDescriptor() const
```

AST · строки 17–20

```
19 Возвращает MakeUnique<FHLODSkinnedMeshComponentDescriptor>()
```

<a id="sym-1362278"></a>

## FHLODSkinnedMeshComponentDescriptor::FHLODSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODInstancedSkinnedMeshComponent.cpp, строка 22 · function

```
FHLODSkinnedMeshComponentDescriptor::FHLODSkinnedMeshComponentDescriptor()
```

AST · строки 22–25

```
24 Записывает в ComponentClass значение UHLODBuilder::GetInstancedSkinnedMeshComponentClass()
```

<a id="sym-1362279"></a>

## FHLODSkinnedMeshComponentDescriptor::InitFrom

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODInstancedSkinnedMeshComponent.cpp, строка 27 · function

```
void FHLODSkinnedMeshComponentDescriptor::InitFrom(const UInstancedSkinnedMeshComponent * Component,bool bInitBodyInstance)
```

AST · строки 27–36

```
29 Вызывает Super::InitFrom(Component, bInitBodyInstance)
32 Если (Mobility == EComponentMobility::Stationary)
34   Записывает в Mobility значение EComponentMobility::Static
```

<a id="sym-1362280"></a>

## UHLODInstancedStaticMeshComponent::UHLODInstancedStaticMeshComponent

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODInstancedStaticMeshComponent.cpp, строка 11 · function

```
UHLODInstancedStaticMeshComponent::UHLODInstancedStaticMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-1362281"></a>

## UHLODInstancedStaticMeshComponent::AllocateISMComponentDescriptor

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODInstancedStaticMeshComponent.cpp, строка 18 · function

```
TUniquePtr<FISMComponentDescriptor> UHLODInstancedStaticMeshComponent::AllocateISMComponentDescriptor() const
```

AST · строки 18–21

```
20 Возвращает MakeUnique<FHLODISMComponentDescriptor>()
```

<a id="sym-1362282"></a>

## UHLODInstancedStaticMeshComponent::SetSourceComponentsToInstancesMap

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODInstancedStaticMeshComponent.cpp, строка 23 · function

```
void UHLODInstancedStaticMeshComponent::SetSourceComponentsToInstancesMap(UHLODInstancedStaticMeshComponent::FSourceComponentsToInstancesMap && InSourceComponentsToInstances)
```

AST · строки 23–26

```
25 Записывает в SourceComponentsToInstances значение MoveTemp(InSourceComponentsToInstances)
```

<a id="sym-1362283"></a>

## UHLODInstancedStaticMeshComponent::GetSourceComponentsToInstancesMap

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODInstancedStaticMeshComponent.cpp, строка 28 · function

```
const UHLODInstancedStaticMeshComponent::FSourceComponentsToInstancesMap & UHLODInstancedStaticMeshComponent::GetSourceComponentsToInstancesMap() const
```

Границы Ctags · строки 28–31

```
30 Возвращает SourceComponentsToInstances
```

<a id="sym-1362284"></a>

## FHLODISMComponentDescriptor::FHLODISMComponentDescriptor

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODInstancedStaticMeshComponent.cpp, строка 33 · function

```
FHLODISMComponentDescriptor::FHLODISMComponentDescriptor()
```

AST · строки 33–36

```
35 Записывает в ComponentClass значение UHLODBuilder::GetInstancedStaticMeshComponentClass()
```

<a id="sym-1362285"></a>

## FHLODISMComponentDescriptor::InitFrom

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODInstancedStaticMeshComponent.cpp, строка 38 · function

```
void FHLODISMComponentDescriptor::InitFrom(const UStaticMeshComponent * Component,bool bInitBodyInstance)
```

AST · строки 38–57

```
40 Вызывает Super::InitFrom(Component, bInitBodyInstance)
43 Записывает в Mobility значение EComponentMobility::Static
44 Записывает в bHasCustomNavigableGeometry значение EHasCustomNavigableGeometry::No
45 Записывает в bSelectable значение true
46 Записывает в bHasPerInstanceHitProxies значение false
47 Записывает в bConsiderForActorPlacementWhenHidden значение false
48 Записывает в bUseDefaultCollision значение true
49 Записывает в bGenerateOverlapEvents значение false
50 Записывает в bOverrideNavigationExport значение false
51 Записывает в bForceNavigationObstacle значение false
52 Записывает в bCanEverAffectNavigation значение false
53 Записывает в bFillCollisionUnderneathForNavmesh значение false
56 Записывает в ComponentClass значение UHLODBuilder::GetInstancedStaticMeshComponentClass()
```

<a id="sym-1362286"></a>

## FHLODISMComponentDescriptor::InitComponent

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODInstancedStaticMeshComponent.cpp, строка 60 · function

```
void FHLODISMComponentDescriptor::InitComponent(UInstancedStaticMeshComponent * ISMComponent) const
```

AST · строки 60–68

```
62 Вызывает Super::InitComponent(ISMComponent)
64 Если (ISMComponent->GetStaticMesh())
66   Вызывает ISMComponent->SetForcedLodModel(ISMComponent->GetStaticMesh()->GetNumLODs())
```

<a id="sym-1362287"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODLayer.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHLODLayer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1362288"></a>

## UHLODLayer::UHLODLayer

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODLayer.cpp, строка 34 · function

```
UHLODLayer::UHLODLayer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 34–44

```
35 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , bIsSpatiallyLoaded(true) , CellSize(25600) , LoadingRange(51200) , HLODActorClass(AWorldPartitionHLOD::StaticClass()) , EditorLoadingBehavior(EHLODLayerEditorLoadingBehavior::Default)
43 Пустое тело функции.
```

<a id="sym-1362289"></a>

## UHLODLayer::DoesRequireWarmup

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODLayer.cpp, строка 47 · function

```
bool UHLODLayer::DoesRequireWarmup() const
```

AST · строки 47–56

```
49 Объявляет — IWorldPartitionHLODUtilitiesModule* WPHLODUtilitiesModule = FModuleManager::Get().LoadModulePtr<IWorldPartitionHLODUtilitiesModule>("WorldPartitionHLODUtilities");
50 Если (IWorldPartitionHLODUtilities* WPHLODUtilities = WPHLODUtilitiesModule != nullptr ? WPHLODUtilitiesModule->GetUtilities() : nullptr)
52   Возвращает WPHLODUtilities->GetHLODBuilderClass(this)->GetDefaultObject<UHLODBuilder>()->RequiresWarmup()
55 Возвращает false
```

<a id="sym-1362290"></a>

## UHLODLayer::GetEngineDefaultHLODLayersSetup

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODLayer.cpp, строка 58 · function

```
UHLODLayer * UHLODLayer::GetEngineDefaultHLODLayersSetup()
```

AST · строки 58–78

```
60 Объявляет — UHLODLayer* Result = nullptr;
62 Если (FConfigFile* EngineConfig = GConfig->FindConfigFileWithBaseName(TEXT("Engine")))
64   Объявляет — FString DefaultHLODLayerName;
65   Если (EngineConfig->GetString(TEXT("/Script/Engine.Engine"), TEXT("DefaultWorldPartitionHLODLayer"), DefaultHLODLayerName))
67     Объявляет — FSoftObjectPath DefaultHLODLayerPath(*DefaultHLODLayerName);
68     Объявляет — TSoftObjectPtr<UHLODLayer> EngineHLODLayerPath(DefaultHLODLayerPath);
70     Если (UHLODLayer* EngineHLODLayer = EngineHLODLayerPath.LoadSynchronous())
72       Записывает в Result значение EngineHLODLayer
77 Возвращает Result
```

<a id="sym-1362291"></a>

## UHLODLayer::DuplicateHLODLayersSetup

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODLayer.cpp, строка 80 · function

```
UHLODLayer * UHLODLayer::DuplicateHLODLayersSetup(UHLODLayer * HLODLayer,const FString & DestinationPath,const FString & Prefix)
```

AST · строки 80–115

```
82 Объявляет — UHLODLayer* Result = nullptr;
84 Объявляет — UHLODLayer* LastHLODLayer = nullptr;
85 Объявляет — UHLODLayer* CurrentHLODLayer = HLODLayer;
87 Цикл с условием — while (CurrentHLODLayer)
89   Объявляет — const FString PackageName = DestinationPath + TEXT("_") + CurrentHLODLayer->GetName();
90   Объявляет — UPackage* Package = CreatePackage(*PackageName);
92   Вызывает Package->MarkAsFullyLoaded()
94   Объявляет — FObjectDuplicationParameters ObjParameters(CurrentHLODLayer, Package);
95   Записывает в ObjParameters.DestName значение FName(Prefix + TEXT("_") + CurrentHLODLayer->GetName())
96   Записывает в ObjParameters.ApplyFlags значение RF_Public | RF_Standalone
98   Объявляет — UHLODLayer* NewHLODLayer = CastChecked<UHLODLayer>(StaticDuplicateObjectEx(ObjParameters));
99   Вызывает check(NewHLODLayer)
101   Если (LastHLODLayer)
103     Вызывает LastHLODLayer->SetParentLayer(NewHLODLayer)
105   Иначе
107     Записывает в Result значение NewHLODLayer
110   Записывает в LastHLODLayer значение NewHLODLayer
111   Записывает в CurrentHLODLayer значение CurrentHLODLayer->GetParentLayer()
114 Возвращает Result
```

<a id="sym-1362292"></a>

## UHLODLayer::PostLoad

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODLayer.cpp, строка 117 · function

```
void UHLODLayer::PostLoad()
```

AST · строки 117–140

```
119 Вызывает Super::PostLoad()
121 Если (!IsTemplate())
123   Объявляет — IWorldPartitionHLODUtilitiesModule* WPHLODUtilitiesModule = FModuleManager::Get().LoadModulePtr<IWorldPartitionHLODUtilitiesModule>("WorldPartitionHLODUtilities");
124   Если (IWorldPartitionHLODUtilities* WPHLODUtilities = WPHLODUtilitiesModule != nullptr ? WPHLODUtilitiesModule->GetUtilities() : nullptr)
126     Объявляет — const UClass* BuilderClass = WPHLODUtilities->GetHLODBuilderClass(this);
127     Объявляет — const UClass* BuilderSettingsClass = BuilderClass ? BuilderClass->GetDefaultObject<UHLODBuilder>()->GetSettingsClass() : nullptr;
129     Если (!HLODBuilderSettings || (BuilderSettingsClass && !HLODBuilderSettings->IsA(BuilderSettingsClass)))
131       Записывает в HLODBuilderSettings значение WPHLODUtilities->CreateHLODBuilderSettings(this)
135   Если (bAlwaysLoaded_DEPRECATED)
137     Записывает в bIsSpatiallyLoaded значение false
```

<a id="sym-1362293"></a>

## UHLODLayer::DeclareConstructClasses

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODLayer.cpp, строка 143 · function

```
void UHLODLayer::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 143–150

```
145 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
146 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(TEXT("/Script/WorldPartitionHLODUtilities.HLODBuilderInstancingSettings")))
147 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(TEXT("/Script/WorldPartitionHLODUtilities.HLODBuilderMeshMerge")))
148 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(TEXT("/Script/WorldPartitionHLODUtilities.HLODBuilderMeshSimplify")))
149 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(TEXT("/Script/WorldPartitionHLODUtilities.HLODBuilderMeshApproximate")))
```

<a id="sym-1362294"></a>

## IsInvalidSourceMaterialReuse

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODLayer.cpp, строка 158 · function

```
bool IsInvalidSourceMaterialReuse(const UHLODLayer * ParentLayer,const UHLODLayer * Layer)
```

AST · строки 158–169

```
160 Если (ParentLayer && ParentLayer->GetHLODBuilderSettings() && Layer->GetHLODBuilderSettings())
162   Если (ParentLayer->GetHLODBuilderSettings()->IsReusingSourceMaterials() && !Layer->GetHLODBuilderSettings()->IsReusingSourceMaterials())
164     Возвращает true
168 Возвращает false
```

<a id="sym-1362295"></a>

## UHLODLayer::PostEditChangeProperty

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODLayer.cpp, строка 171 · function

```
void UHLODLayer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 171–251

```
173 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
175 Объявляет — const FName PropertyName = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : FName();
178 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UHLODLayer, LayerType) || PropertyName == GET_MEMBER_NAME_CHECKED(UHLODLayer, HLODBuilderClass))
181   Объявляет — IWorldPartitionHLODUtilitiesModule* WPHLODUtilitiesModule = FModuleManager::Get().LoadModulePtr<IWorldPartitionHLODUtilitiesModule>("WorldPartitionHLODUtilities");
182   Объявляет — IWorldPartitionHLODUtilities* WPHLODUtilities = WPHLODUtilitiesModule != nullptr ? WPHLODUtilitiesModule->GetUtilities() : nullptr;
183   Если (WPHLODUtilities != nullptr)
185     Записывает в HLODBuilderSettings значение WPHLODUtilities->CreateHLODBuilderSettings(this)
188 Иначе
188   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UHLODLayer, ParentLayer))
190     Объявляет — bool bInvalidParentLayer = false;
192     Объявляет — TSet<const UHLODLayer*> VisitedHLODLayers;
193     Объявляет — const UHLODLayer* CurHLODLayer = ParentLayer;
194     Цикл с условием — while (CurHLODLayer)
196       Объявляет — bool bHLODLayerWasAlreadyInSet;
197       Вызывает VisitedHLODLayers.Add(CurHLODLayer, &bHLODLayerWasAlreadyInSet)
198       Если (bHLODLayerWasAlreadyInSet)
200         Записывает в bInvalidParentLayer значение true
201         Вызывает UE_LOGF(LogHLODLayer, Error, "Circular HLOD parent chain detected: HLODLayer=%ls ParentLayer=%ls", *GetName(), *ParentLayer->GetName())
202         Выходит из ближайшего цикла или switch — break;
204       Записывает в CurHLODLayer значение CurHLODLayer->GetParentLayer()
207     Если (IsInvalidSourceMaterialReuse(ParentLayer, this))
209       Вызывает UE_LOGF(LogHLODLayer, Error, "Invalid HLOD settings. Parent layer %ls will reuse private materials created for this HLOD layer. Common error is to use an \"instancing\" parent layer, or a \"merged\" parent layer set to not merge materials. Change the type of HLOD generated by the parent layer or assign a new parent layer.", *ParentLayer->GetPathName())
210       Записывает в bInvalidParentLayer значение true
213     Если (bInvalidParentLayer)
215       Записывает в ParentLayer значение nullptr
217       Объявляет — FText FormattedMessage = LOCTEXT("NotifyInvalidHLODParentLayer", "Invalid Parent HLOD Layer specified, see log for more details.");
220       Объявляет — FNotificationInfo Info(FormattedMessage);
221       Записывает в Info.ExpireDuration значение 5.0f
222       Записывает в Info.bFireAndForget значение true
223       Записывает в Info.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Error"))
224       Вызывает FSlateNotificationManager::Get().AddNotification(Info)
227   Иначе
227     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UHLODLayer, EditorLoadingBehavior))
230       Если (EditorLoadingBehavior == EHLODLayerEditorLoadingBehavior::ForceLoaded && LayerType == EHLODLayerType::Instancing)
232         Объявляет — FSuppressableWarningDialog::FSetupInfo Info( LOCTEXT("InstancingHLODLoadWarning_Message", "Loading Instancing HLOD actors in the editor can have significant performance and memory implications, as this may lead to a lot of assets being loaded.\n\nAre you sure you want to enable editor loading for this HLOD layer?"), LOCTEXT("InstancingHLODLoadWarning_Title", "Warning: Loading Instancing HLOD Layer"), TEXT("InstancingHLODLayerEditorLoadingWarning") );
237         Записывает в Info.ConfirmText значение LOCTEXT("InstancingHLODLoadWarning_Confirm", "Yes")
238         Записывает в Info.CancelText значение LOCTEXT("InstancingHLODLoadWarning_Cancel", "No")
240         Объявляет — FSuppressableWarningDialog WarningDialog(Info);
241         Если (WarningDialog.ShowModal() == FSuppressableWarningDialog::Cancel)
244           Записывает в EditorLoadingBehavior значение EHLODLayerEditorLoadingBehavior::Default
249       Вызывает IWorldPartitionActorLoaderInterface::RefreshLoadedState(true)
```

<a id="sym-1362296"></a>

## UHLODLayer::IsDataValid

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODLayer.cpp, строка 253 · function

```
EDataValidationResult UHLODLayer::IsDataValid(class FDataValidationContext & Context) const
```

AST · строки 253–264

```
255 Объявляет — EDataValidationResult Result = CombineDataValidationResults(Super::IsDataValid(Context), EDataValidationResult::Valid);
257 Если (IsInvalidSourceMaterialReuse(ParentLayer, this))
259   Записывает в Result значение EDataValidationResult::Invalid
260   Вызывает Context.AddError(LOCTEXT("ParentReusingSourceMaterial", "Invalid HLOD settings. Assigned parent layer will reuse private materials created for this HLOD layer. Common error is to use an \"instancing\" parent layer, or a \"merged\" parent layer set to not merge materials. Change the type of HLOD generated by the parent layer or assign a new parent layer."))
263 Возвращает Result
```

<a id="sym-1362297"></a>

## UHLODLayer::GetRuntimeGridName

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODLayer.cpp, строка 266 · function

```
FName UHLODLayer::GetRuntimeGridName(uint32 InLODLevel,int32 InCellSize,double InLoadingRange)
```

AST · строки 266–269

```
268 Возвращает *FString::Format(TEXT("HLOD{0}_{1}m_{2}m"), { InLODLevel, int32(InCellSize * 0.01f), int32(InLoadingRange * 0.01f)})
```

<a id="sym-1362298"></a>

## UHLODLayer::GetRuntimeGrid

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODLayer.cpp, строка 271 · function

```
FName UHLODLayer::GetRuntimeGrid(uint32 InHLODLevel) const
```

AST с фрагментами · строки 271–276

```
273 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return
274 Операция — !IsSpatiallyLoaded() ? NAME_None : GetRuntimeGridName(InHLODLevel, CellSize, LoadingRange)
275 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1362299"></a>

## UHLODLayer::ComputeHLODHash

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODLayer.cpp, строка 278 · function

```
void UHLODLayer::ComputeHLODHash(FHLODHashBuilder & InHashBuilder) const
```

AST · строки 278–297

```
281 Вызывает InHashBuilder.HashField(LayerType, GET_MEMBER_NAME_CHECKED(UHLODLayer, LayerType))
283 Если (HLODBuilderSettings)
285   Вызывает HLODBuilderSettings->ComputeHLODHash(InHashBuilder)
288 Если (HLODModifierClass.Get())
290   Вызывает InHashBuilder.HashField(HLODModifierClass->GetPathName(), GET_MEMBER_NAME_CHECKED(UHLODLayer, HLODModifierClass))
293 Если (bForceRayTracingFarField)
295   Вызывает InHashBuilder.HashField(bForceRayTracingFarField, GET_MEMBER_NAME_CHECKED(UHLODLayer, bForceRayTracingFarField))
```

<a id="sym-1362300"></a>

## UHLODLayer::MustBeLoadedOnServer

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODLayer.cpp, строка 299 · function

```
bool UHLODLayer::MustBeLoadedOnServer() const
```

AST · строки 299–302

```
301 Возвращает HLODModifierClass && HLODModifierClass->GetDefaultObject<UWorldPartitionHLODModifier>()->MustBeLoadedOnServer()
```

<a id="sym-1362301"></a>

## UWorldPartitionHLODModifier::UWorldPartitionHLODModifier

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODModifier.cpp, строка 8 · function

```
UWorldPartitionHLODModifier::UWorldPartitionHLODModifier(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1362302"></a>

## AWorldPartitionHLODOnlyLevelInstance::AWorldPartitionHLODOnlyLevelInstance

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.cpp, строка 11 · function

```
AWorldPartitionHLODOnlyLevelInstance::AWorldPartitionHLODOnlyLevelInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–20

```
12 Инициализирует — : Super(ObjectInitializer) , LevelInstanceActorGuid(this) , LevelInstanceActorImpl(this)
16 Записывает в RootComponent значение CreateDefaultSubobject<ULevelInstanceComponent>(TEXT("Root"))
17 Записывает в RootComponent->Mobility значение EComponentMobility::Static
19 Записывает в bIsEditorOnlyActor значение true
```

<a id="sym-1362303"></a>

## AWorldPartitionHLODOnlyLevelInstance::GetLevelInstanceID

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.cpp, строка 22 · function

```
const FLevelInstanceID & AWorldPartitionHLODOnlyLevelInstance::GetLevelInstanceID() const
```

Возвращает результат LevelInstanceActorImpl.GetLevelInstanceID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 22–25

```
24 Возвращает LevelInstanceActorImpl.GetLevelInstanceID()
```

<a id="sym-1362304"></a>

## AWorldPartitionHLODOnlyLevelInstance::HasValidLevelInstanceID

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.cpp, строка 27 · function

```
bool AWorldPartitionHLODOnlyLevelInstance::HasValidLevelInstanceID() const
```

Возвращает результат LevelInstanceActorImpl.HasValidLevelInstanceID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LevelInstanceActorImpl.HasValidLevelInstanceID()
```

<a id="sym-1362305"></a>

## AWorldPartitionHLODOnlyLevelInstance::GetLevelInstanceGuid

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.cpp, строка 32 · function

```
const FGuid & AWorldPartitionHLODOnlyLevelInstance::GetLevelInstanceGuid() const
```

Возвращает результат LevelInstanceActorGuid.GetGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 32–35

```
34 Возвращает LevelInstanceActorGuid.GetGuid()
```

<a id="sym-1362306"></a>

## AWorldPartitionHLODOnlyLevelInstance::GetWorldAsset

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.cpp, строка 37 · function

```
const TSoftObjectPtr<UWorld> & AWorldPartitionHLODOnlyLevelInstance::GetWorldAsset() const
```

Границы Ctags · строки 37–40

```
39 Возвращает WorldAsset
```

<a id="sym-1362307"></a>

## AWorldPartitionHLODOnlyLevelInstance::IsLoadingEnabled

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.cpp, строка 42 · function

```
bool AWorldPartitionHLODOnlyLevelInstance::IsLoadingEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-1362308"></a>

## AWorldPartitionHLODOnlyLevelInstance::SetWorldAsset

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.cpp, строка 47 · function

```
bool AWorldPartitionHLODOnlyLevelInstance::SetWorldAsset(TSoftObjectPtr<UWorld> InWorldAsset)
```

AST · строки 47–51

```
49 Записывает в WorldAsset значение InWorldAsset
50 Возвращает true
```

<a id="sym-1362309"></a>

## AWorldPartitionHLODOnlyLevelInstance::GetLevelInstanceComponent

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.cpp, строка 54 · function

```
ULevelInstanceComponent * AWorldPartitionHLODOnlyLevelInstance::GetLevelInstanceComponent() const
```

AST · строки 54–57

```
56 Возвращает Cast<ULevelInstanceComponent>(RootComponent)
```

<a id="sym-1362310"></a>

## AWorldPartitionHLODOnlyLevelInstance::GetDesiredRuntimeBehavior

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.cpp, строка 59 · function

```
ELevelInstanceRuntimeBehavior AWorldPartitionHLODOnlyLevelInstance::GetDesiredRuntimeBehavior() const
```

AST · строки 59–62

```
61 Возвращает ELevelInstanceRuntimeBehavior::LevelStreaming
```

<a id="sym-1362311"></a>

## AWorldPartitionHLODOnlyLevelInstance::GetDefaultRuntimeBehavior

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.cpp, строка 64 · function

```
ELevelInstanceRuntimeBehavior AWorldPartitionHLODOnlyLevelInstance::GetDefaultRuntimeBehavior() const
```

AST · строки 64–67

```
66 Возвращает ELevelInstanceRuntimeBehavior::LevelStreaming
```

<a id="sym-1362312"></a>

## AWorldPartitionHLODOnlyLevelInstance::HasStandaloneHLOD

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.cpp, строка 69 · function

```
bool AWorldPartitionHLODOnlyLevelInstance::HasStandaloneHLOD() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–72

```
71 Возвращает true
```

<a id="sym-1362313"></a>

## AWorldPartitionHLODOnlyLevelInstance::CanEditChange

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.cpp, строка 74 · function

```
bool AWorldPartitionHLODOnlyLevelInstance::CanEditChange(const FProperty * InProperty) const
```

AST · строки 74–87

```
76 Если (!Super::CanEditChange(InProperty))
78   Возвращает false
81 Если (InProperty && InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(AActor, bIsEditorOnlyActor))
83   Возвращает false
86 Возвращает true
```

<a id="sym-1362314"></a>

## AWorldPartitionHLODOnlyLevelInstance::PostRegisterAllComponents

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.cpp, строка 90 · function

```
void AWorldPartitionHLODOnlyLevelInstance::PostRegisterAllComponents()
```

AST · строки 90–98

```
92 Вызывает Super::PostRegisterAllComponents()
94 Если (LevelInstanceActorGuid.IsValid())
96   Вызывает LevelInstanceActorImpl.RegisterLevelInstance()
```

<a id="sym-1362315"></a>

## AWorldPartitionHLODOnlyLevelInstance::PostUnregisterAllComponents

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.cpp, строка 100 · function

```
void AWorldPartitionHLODOnlyLevelInstance::PostUnregisterAllComponents()
```

AST · строки 100–105

```
102 Вызывает Super::PostUnregisterAllComponents()
104 Вызывает LevelInstanceActorImpl.UnregisterLevelInstance()
```

<a id="sym-1362316"></a>

## AWorldPartitionHLODOnlyLevelInstance::CreateClassActorDesc

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODOnlyLevelInstanceActor.cpp, строка 108 · function

```
TUniquePtr<FWorldPartitionActorDesc> AWorldPartitionHLODOnlyLevelInstance::CreateClassActorDesc() const
```

AST · строки 108–111

```
110 Возвращает TUniquePtr<FWorldPartitionActorDesc>(new FLevelInstanceActorDesc())
```

<a id="sym-1362317"></a>

## UWorldPartitionHLODProvider::UWorldPartitionHLODProvider

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODProviderInterface.cpp, строка 8 · function

```
UWorldPartitionHLODProvider::UWorldPartitionHLODProvider(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1362318"></a>

## UHLODRebuildPolicyData::UHLODRebuildPolicyData

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRebuildPolicy.cpp, строка 6 · function

```
UHLODRebuildPolicyData::UHLODRebuildPolicyData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6–9

```
7 Инициализирует — : Super(ObjectInitializer)
8 Пустое тело функции.
```

<a id="sym-1362319"></a>

## UHLODRebuildPolicy::UHLODRebuildPolicy

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRebuildPolicy.cpp, строка 11 · function

```
UHLODRebuildPolicy::UHLODRebuildPolicy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-1362320"></a>

## UHLODRebuildPolicy::GetRebuildPoliciesClasses

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRebuildPolicy.cpp, строка 18 · function

```
TArray<TSubclassOf<UHLODRebuildPolicy>> UHLODRebuildPolicy::GetRebuildPoliciesClasses()
```

AST · строки 18–54

```
20 Объявляет — TArray<TSubclassOf<UHLODRebuildPolicy>> HLODRebuildPoliciesClasses;
22 Объявляет — auto AddPolicyClass = [&HLODRebuildPoliciesClasses](const FSoftObjectPath& ObjectPath) { UObject* FoundObject = ObjectPath.TryLoad(nullptr, LOAD_Quiet); if (FoundObject) { TSubclassOf<UHLODRebuildPolicy> PolicyClass = Cast<UClass>(FoundObject); if (PolicyClass) { HLODRebuildPoliciesClasses.AddUnique(PolicyClass); } else { UE_LOGF(LogHLODBuilder, Warning, "Invalid rebuild policy class specified: %ls", *ObjectPath.ToString()); } } else { UE_LOGF(LogHLODBuilder, Warning, "Rebuild policy class not found: %ls", *ObjectPath.ToString()); } };
43 Перебор — for (const FSoftObjectPath& HLODRebuildPolicyClassPath : UHLODRebuildPolicy::StaticClass()->GetDefaultObject<UHLODRebuildPolicy>()->HLODRebuildPolicies)
45   Вызывает AddPolicyClass(HLODRebuildPolicyClassPath)
48 Если (HLODRebuildPoliciesClasses.IsEmpty())
50   Вызывает AddPolicyClass(FSoftObjectPath(TEXT("/Script/WorldPartitionHLODUtilities.HLODRebuildPolicyHashCompare")))
53 Возвращает HLODRebuildPoliciesClasses
```

<a id="sym-1362321"></a>

## UHLODRebuildPolicy::GetRebuildPoliciesClasses::__anon36f6ea7d0102

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRebuildPolicy.cpp, строка 23 · function

```
UHLODRebuildPolicy::GetRebuildPoliciesClasses::__anon36f6ea7d0102(const FSoftObjectPath& ObjectPath)
```

Лямбда AST · строки 23–41

```
22 Захват лямбды — [&HLODRebuildPoliciesClasses]
24 Объявляет — UObject* FoundObject = ObjectPath.TryLoad(nullptr, LOAD_Quiet);
25 Если (FoundObject)
27   Объявляет — TSubclassOf<UHLODRebuildPolicy> PolicyClass = Cast<UClass>(FoundObject);
28   Если (PolicyClass)
30     Вызывает HLODRebuildPoliciesClasses.AddUnique(PolicyClass)
32   Иначе
34     Вызывает UE_LOGF(LogHLODBuilder, Warning, "Invalid rebuild policy class specified: %ls", *ObjectPath.ToString())
37 Иначе
39   Вызывает UE_LOGF(LogHLODBuilder, Warning, "Rebuild policy class not found: %ls", *ObjectPath.ToString())
```

<a id="sym-1362322"></a>

## UHLODRebuildPolicy::ComputeDataForRebuildPolicies

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRebuildPolicy.cpp, строка 56 · function

```
FHLODRebuildPolicyDataSet UHLODRebuildPolicy::ComputeDataForRebuildPolicies(const AWorldPartitionHLOD * InHLODActor,const TArray<UActorComponent * > & InSourceComponents,const bool bInForComparison)
```

AST · строки 56–84

```
58 Объявляет — FHLODRebuildPolicyDataSet HLODRebuildPolicyDataSet;
60 Перебор — for (TSubclassOf<UHLODRebuildPolicy> HLODRebuildPolicyClass : GetRebuildPoliciesClasses())
62   Объявляет — UHLODRebuildPolicy* UHLODRebuildPolicyCDO = HLODRebuildPolicyClass.GetDefaultObject();
63   Вызывает check(UHLODRebuildPolicyCDO)
65   Объявляет — UHLODRebuildPolicyData* OldData = nullptr;
66   Если (bInForComparison)
68     Объявляет — const FHLODRebuildPolicyDataSet& BaselineHLODRebuildPolicyDataSet = InHLODActor->GetHLODRebuildPolicyDataSet();
69     Объявляет — const TObjectPtr<UHLODRebuildPolicyData>* OldDataPtr = BaselineHLODRebuildPolicyDataSet.FindByPredicate([UHLODRebuildPolicyCDO](const TObjectPtr<UHLODRebuildPolicyData>& Entry) { return Entry.IsA(UHLODRebuildPolicyCDO->GetRebuildPolicyDataType()); });
70     Если (OldDataPtr)
72       Записывает в OldData значение *OldDataPtr
76   Объявляет — UHLODRebuildPolicyData* NewData = UHLODRebuildPolicyCDO->ComputeDataForRebuildPolicy(InHLODActor, InSourceComponents, OldData);
77   Если (NewData)
79     Вызывает HLODRebuildPolicyDataSet.Emplace(NewData)
83 Возвращает HLODRebuildPolicyDataSet
```

<a id="sym-1362323"></a>

## UHLODRebuildPolicy::ComputeDataForRebuildPolicies::__anon36f6ea7d0202

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRebuildPolicy.cpp, строка 69 · function

```
UHLODRebuildPolicy::ComputeDataForRebuildPolicies::__anon36f6ea7d0202(const TObjectPtr<UHLODRebuildPolicyData>& Entry)
```

Лямбда AST · строки 69–69

```
69 Захват лямбды — [UHLODRebuildPolicyCDO]
69 Возвращает Entry.IsA(UHLODRebuildPolicyCDO->GetRebuildPolicyDataType())
```

<a id="sym-1362324"></a>

## UHLODRebuildPolicy::Evaluate

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRebuildPolicy.cpp, строка 86 · function

```
EHLODRebuildPolicyDecision UHLODRebuildPolicy::Evaluate(const AWorldPartitionHLOD * InHLODActor,const FHLODRebuildPolicyDataSet & InOldData,const FHLODRebuildPolicyDataSet & InNewData)
```

AST · строки 86–143

```
88 Объявляет — EHLODRebuildPolicyDecision FinalDecision = EHLODRebuildPolicyDecision::None;
90 Вызывает UE_LOGF(LogHLODBuilder, Display, "Evaluating HLOD rebuild policies...")
92 Перебор — for (TSubclassOf<UHLODRebuildPolicy> HLODRebuildPolicyClass : GetRebuildPoliciesClasses())
94   Объявляет — UHLODRebuildPolicy* UHLODRebuildPolicyCDO = HLODRebuildPolicyClass.GetDefaultObject();
95   Вызывает check(UHLODRebuildPolicyCDO)
98   Объявляет — const TObjectPtr<UHLODRebuildPolicyData>* OldHLODRebuildPolicyDataPtr = InOldData.FindByPredicate([UHLODRebuildPolicyCDO](const TObjectPtr<UHLODRebuildPolicyData>& Entry) { return Entry.IsA(UHLODRebuildPolicyCDO->GetRebuildPolicyDataType()); });
99   Объявляет — const UHLODRebuildPolicyData* OldHLODRebuildPolicyData = nullptr;
100   Если (OldHLODRebuildPolicyDataPtr)
102     Записывает в OldHLODRebuildPolicyData значение *OldHLODRebuildPolicyDataPtr
106   Объявляет — const TObjectPtr<UHLODRebuildPolicyData>* NewHLODRebuildPolicyDataPtr = InNewData.FindByPredicate([UHLODRebuildPolicyCDO](const TObjectPtr<UHLODRebuildPolicyData>& Entry) { return Entry.IsA(UHLODRebuildPolicyCDO->GetRebuildPolicyDataType()); });
107   Объявляет — const UHLODRebuildPolicyData* NewHLODRebuildPolicyData = nullptr;
108   Если (NewHLODRebuildPolicyDataPtr)
110     Записывает в NewHLODRebuildPolicyData значение *NewHLODRebuildPolicyDataPtr
113   Если (!NewHLODRebuildPolicyData)
115     Переходит к следующей итерации — continue;
118   Объявляет — FString Reason;
119   Объявляет — EHLODRebuildPolicyDecision Decision = UHLODRebuildPolicyCDO->Evaluate(InHLODActor, OldHLODRebuildPolicyData, NewHLODRebuildPolicyData, Reason);
121   Объявляет — FString PolicyName = UHLODRebuildPolicyCDO->GetClass()->GetName();
122   Объявляет — FString DecisionString = StaticEnum<EHLODRebuildPolicyDecision>()->GetNameStringByValue(static_cast<int64>(Decision));
124   Вызывает UE_CLOGF( Reason.IsEmpty(), LogHLODBuilder, Display, " * %ls -> %ls", *PolicyName, *DecisionString)
125   Вызывает UE_CLOGF(!Reason.IsEmpty(), LogHLODBuilder, Display, " * %ls -> %ls (%ls)", *PolicyName, *DecisionString, *Reason)
127   Если (Decision != EHLODRebuildPolicyDecision::None)
129     Записывает в FinalDecision значение Decision
133   Если (FinalDecision == EHLODRebuildPolicyDecision::RejectRebuild)
135     Выходит из ближайшего цикла или switch — break;
139 Объявляет — FString FinalDecisionString = StaticEnum<EHLODRebuildPolicyDecision>()->GetNameStringByValue(static_cast<int64>(FinalDecision));
140 Вызывает UE_LOGF(LogHLODBuilder, Display, "Evaluated HLOD rebuild policies, final decision: %ls", *FinalDecisionString)
142 Возвращает FinalDecision
```

<a id="sym-1362325"></a>

## UHLODRebuildPolicy::Evaluate::__anon36f6ea7d0302

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRebuildPolicy.cpp, строка 98 · function

```
UHLODRebuildPolicy::Evaluate::__anon36f6ea7d0302(const TObjectPtr<UHLODRebuildPolicyData>& Entry)
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [UHLODRebuildPolicyCDO]
98 Возвращает Entry.IsA(UHLODRebuildPolicyCDO->GetRebuildPolicyDataType())
```

<a id="sym-1362326"></a>

## UHLODRebuildPolicy::Evaluate::__anon36f6ea7d0402

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRebuildPolicy.cpp, строка 106 · function

```
UHLODRebuildPolicy::Evaluate::__anon36f6ea7d0402(const TObjectPtr<UHLODRebuildPolicyData>& Entry)
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — [UHLODRebuildPolicyCDO]
106 Возвращает Entry.IsA(UHLODRebuildPolicyCDO->GetRebuildPolicyDataType())
```

<a id="sym-1362327"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHLODRuntimeSubsystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1362328"></a>

## HLODRuntimeSubsystemCVarSinkFunction

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 73 · function

```
void HLODRuntimeSubsystemCVarSinkFunction()
```

AST · строки 73–94

```
76 Если (!GIsRHIInitialized)
78   Завершает вызов без значения
82 Объявляет — bool bNewWarmupEnabled = UWorldPartitionHLODRuntimeSubsystem::IsWarmupEnabled();
83 Если (FHLODRuntimeSubsystem::bWarmupEnabled == bNewWarmupEnabled)
85   Завершает вызов без значения
89 Записывает в FHLODRuntimeSubsystem::bWarmupEnabled значение bNewWarmupEnabled
90 Перебор — for (UWorldPartitionHLODRuntimeSubsystem* HLODRuntimeSubsystem : TObjectRange<UWorldPartitionHLODRuntimeSubsystem>(RF_ClassDefaultObject | RF_ArchetypeObject, false, EInternalObjectFlags::Garbage))
92   Вызывает HLODRuntimeSubsystem->OnCVarsChanged()
```

<a id="sym-1362329"></a>

## CVarHLODSink

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 96 · prototype

```
FAutoConsoleVariableSink CVarHLODSink(FConsoleCommandDelegate::CreateStatic (& HLODRuntimeSubsystemCVarSinkFunction))
```

Реализация для этой записи пока не установлена.

<a id="sym-1362330"></a>

## FHLODRuntimeSubsystem::GetRuntimeCell

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 100 · function

```
const UWorldPartitionRuntimeCell * FHLODRuntimeSubsystem::GetRuntimeCell(IWorldPartitionHLODObject * InWorldPartitionHLOD)
```

AST · строки 100–105

```
102 Объявляет — const ULevel* Level = InWorldPartitionHLOD->GetHLODLevel();
103 Объявляет — const ULevelStreaming* LevelStreaming = FLevelUtils::FindStreamingLevel(Level);
104 Возвращает LevelStreaming ? Cast<const UWorldPartitionRuntimeCell>(LevelStreaming->GetWorldPartitionCell()) : nullptr
```

<a id="sym-1362331"></a>

## FHLODRuntimeSubsystem::GetWorldPartition

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 107 · function

```
UWorldPartition * FHLODRuntimeSubsystem::GetWorldPartition(IWorldPartitionHLODObject * InWorldPartitionHLOD)
```

AST · строки 107–120

```
110 Если (UWorldPartition* WorldPartition = InWorldPartitionHLOD->GetHLODLevel()->GetWorldPartition())
112   Возвращает WorldPartition
114 Иначе
114   Если (const UWorldPartitionRuntimeCell* RuntimeCell = GetRuntimeCell(InWorldPartitionHLOD))
116     Возвращает RuntimeCell->GetOuterWorld()->GetWorldPartition()
119 Возвращает nullptr
```

<a id="sym-1362332"></a>

## FHLODResourcesResidencySceneViewExtension::FHLODResourcesResidencySceneViewExtension

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 127 · function

```
FHLODResourcesResidencySceneViewExtension::FHLODResourcesResidencySceneViewExtension(const FAutoRegister & AutoRegister,UWorld * InWorld)
```

AST · строки 127–130

```
128 Инициализирует — : FWorldSceneViewExtension(AutoRegister, InWorld)
129 Пустое тело функции.
```

<a id="sym-1362333"></a>

## FHLODResourcesResidencySceneViewExtension::SetupViewFamily

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 132 · function

```
void FHLODResourcesResidencySceneViewExtension::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-1362334"></a>

## FHLODResourcesResidencySceneViewExtension::SetupView

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 133 · function

```
void FHLODResourcesResidencySceneViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-1362335"></a>

## FHLODResourcesResidencySceneViewExtension::BeginRenderViewFamily

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 134 · function

```
void FHLODResourcesResidencySceneViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 134–137

```
136 Вызывает GetWorld()->GetSubsystem<UWorldPartitionHLODRuntimeSubsystem>()->OnBeginRenderViews(InViewFamily)
```

<a id="sym-1362336"></a>

## UWorldPartitionHLODRuntimeSubsystem::UWorldPartitionHLODRuntimeSubsystem

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 141 · function

```
UWorldPartitionHLODRuntimeSubsystem::UWorldPartitionHLODRuntimeSubsystem()
```

AST · строки 141–145

```
142 Инициализирует — : UWorldSubsystem() , bCachedShouldPerformWarmup(FHLODRuntimeSubsystem::bWarmupEnabled)
144 Пустое тело функции.
```

<a id="sym-1362337"></a>

## __anoneea9bc390102

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 153 · function

```
__anoneea9bc390102(const TArray<FString>& Args)
```

Лямбда AST · строки 153–186

```
152 Захват лямбды — []
154 Записывает в UWorldPartitionHLODRuntimeSubsystem::WorldPartitionHLODEnabled значение (Args.Num() != 1) || (Args[0] != TEXT("0"))
155 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
157   Объявляет — UWorld* World = Context.World();
158   Если (World && World->IsGameWorld())
160     Если (UWorldPartitionHLODRuntimeSubsystem* HLODSubSystem = World->GetSubsystem<UWorldPartitionHLODRuntimeSubsystem>())
162       Перебор — for (const auto& KeyValuePair : HLODSubSystem->WorldPartitionsHLODRuntimeData)
164         Перебор — for (const auto& CellHLODMapping : KeyValuePair.Value.CellsData)
166           Объявляет — const FCellData& CellData = CellHLODMapping.Value;
167           Объявляет — bool bIsHLODVisible = UWorldPartitionHLODRuntimeSubsystem::WorldPartitionHLODEnabled && !CellData.bIsCellVisible;
168           Перебор — for (IWorldPartitionHLODObject* HLODObject : CellData.LoadedHLODs)
170             Вызывает HLODObject->SetVisibility(bIsHLODVisible)
176       Перебор — for (const TPair<FGuid, TSet<IWorldPartitionHLODObject*>>& Pair : HLODSubSystem->StandaloneHLODObjectsReferencingUnloadedCells)
178         Перебор — for (IWorldPartitionHLODObject* HLODObject : Pair.Value)
180           Вызывает HLODObject->SetVisibility(UWorldPartitionHLODRuntimeSubsystem::WorldPartitionHLODEnabled)
```

<a id="sym-1362338"></a>

## UWorldPartitionHLODRuntimeSubsystem::IsHLODEnabled

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 189 · function

```
bool UWorldPartitionHLODRuntimeSubsystem::IsHLODEnabled()
```

AST · строки 189–192

```
191 Возвращает UWorldPartitionHLODRuntimeSubsystem::WorldPartitionHLODEnabled
```

<a id="sym-1362339"></a>

## UWorldPartitionHLODRuntimeSubsystem::IsWarmupEnabled

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 194 · function

```
bool UWorldPartitionHLODRuntimeSubsystem::IsWarmupEnabled()
```

AST · строки 194–222

```
197 Объявляет — const bool bWarmupEnabled = CVarHLODWarmupEnabled.GetValueOnGameThread() != 0;
198 Если (!bWarmupEnabled)
200   Возвращает false
204 Если (CVarHLODWarmupNumFrames.GetValueOnGameThread() <= 0)
206   Возвращает false
210 Объявляет — const EShaderPlatform ShaderPlatform = GShaderPlatformForFeatureLevel[GMaxRHIFeatureLevel];
211 Объявляет — const bool bNaniteEnabled = UseNanite(ShaderPlatform);
212 Объявляет — const bool bVirtualTextureEnabled = UseVirtualTexturing(ShaderPlatform);
213 Объявляет — const bool bWarmupNanite = CVarHLODWarmupNanite.GetValueOnGameThread() != 0;
214 Объявляет — const bool bWarmupVT = CVarHLODWarmupVT.GetValueOnGameThread() != 0;
215 Объявляет — const bool bWarmupNeeded = (bNaniteEnabled && bWarmupNanite) || (bVirtualTextureEnabled && bWarmupVT);
216 Если (!bWarmupNeeded)
218   Возвращает false
221 Возвращает true
```

<a id="sym-1362340"></a>

## UWorldPartitionHLODRuntimeSubsystem::DoesSupportWorldType

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 224 · function

```
bool UWorldPartitionHLODRuntimeSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

AST · строки 224–227

```
226 Возвращает WorldType == EWorldType::Game || WorldType == EWorldType::PIE
```

<a id="sym-1362341"></a>

## UWorldPartitionHLODRuntimeSubsystem::Initialize

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 229 · function

```
void UWorldPartitionHLODRuntimeSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 229–245

```
232 Вызывает Collection.InitializeDependency<UWorldPartitionSubsystem>()
234 Вызывает Super::Initialize(Collection)
236 Объявляет — UWorld* World = GetWorld();
237 Вызывает check(World->IsGameWorld())
239 Вызывает GetWorld()->OnWorldPartitionInitialized().AddUObject(this, &UWorldPartitionHLODRuntimeSubsystem::OnWorldPartitionInitialized)
240 Вызывает GetWorld()->OnWorldPartitionUninitialized().AddUObject(this, &UWorldPartitionHLODRuntimeSubsystem::OnWorldPartitionUninitialized)
242 Записывает в bCachedShouldPerformWarmup значение ShouldPerformWarmup()
244 Записывает в SceneViewExtension значение FSceneViewExtensions::NewExtension<FHLODResourcesResidencySceneViewExtension>(World)
```

<a id="sym-1362342"></a>

## UWorldPartitionHLODRuntimeSubsystem::Deinitialize

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 247 · function

```
void UWorldPartitionHLODRuntimeSubsystem::Deinitialize()
```

AST · строки 247–253

```
249 Вызывает Super::Deinitialize()
251 Вызывает GetWorld()->OnWorldPartitionInitialized().RemoveAll(this)
252 Вызывает GetWorld()->OnWorldPartitionUninitialized().RemoveAll(this)
```

<a id="sym-1362343"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnWorldPartitionInitialized

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 255 · function

```
void UWorldPartitionHLODRuntimeSubsystem::OnWorldPartitionInitialized(UWorldPartition * InWorldPartition)
```

AST · строки 255–292

```
257 Если (InWorldPartition && InWorldPartition->IsStreamingEnabled())
259   Вызывает check(!WorldPartitionsHLODRuntimeData.Contains(InWorldPartition))
261   Объявляет — FWorldPartitionHLODRuntimeData& WorldPartitionHLODRuntimeData = WorldPartitionsHLODRuntimeData.Add(InWorldPartition, FWorldPartitionHLODRuntimeData());
264   Если (InWorldPartition && InWorldPartition->RuntimeHash)
266     Вызывает InWorldPartition->RuntimeHash->ForEachStreamingCells([this, &WorldPartitionHLODRuntimeData, &InWorldPartition](const UWorldPartitionRuntimeCell* Cell) { UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Registering cell %ls - %ls", *Cell->GetGuid().ToString(), *Cell->GetDebugName()); FCellData& CellData = WorldPartitionHLODRuntimeData.CellsData.Emplace(Cell->GetGuid()); if (InWorldPartition->HasStandaloneHLOD()) { StandaloneHLODCellToWorldPartitionMap.Add(Cell->GetGuid(), InWorldPartition); // If we have Standalone HLOD Actor for this cell, attach it to the cell if (TSet<IWorldPartitionHLODObject*>* StandaloneHLODObjects = StandaloneHLODObjectsReferencingUnloadedCells.Find(Cell->GetGuid())) { for (IWorldPartitionHLODObject* HLODObject : (*StandaloneHLODObjects)) { CellData.LoadedHLODs.Add(HLODObject); HLODObject->SetVisibility(UWorldPartitionHLODRuntimeSubsystem::WorldPartitionHLODEnabled && !CellData.bIsCellVisible); UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Attached Standalone HLOD %ls to cell %ls", *HLODObject->GetHLODNameOrLabel(), *Cell->GetGuid().ToString()); } StandaloneHLODObjectsReferencingUnloadedCells.Remove(Cell->GetGuid()); } } return true; })
```

<a id="sym-1362344"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnWorldPartitionInitialized::__anoneea9bc390202

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 267 · function

```
UWorldPartitionHLODRuntimeSubsystem::OnWorldPartitionInitialized::__anoneea9bc390202(const UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 267–289

```
266 Захват лямбды — [this, &WorldPartitionHLODRuntimeData, &InWorldPartition]
268 Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Registering cell %ls - %ls", *Cell->GetGuid().ToString(), *Cell->GetDebugName())
270 Объявляет — FCellData& CellData = WorldPartitionHLODRuntimeData.CellsData.Emplace(Cell->GetGuid());
272 Если (InWorldPartition->HasStandaloneHLOD())
274   Вызывает StandaloneHLODCellToWorldPartitionMap.Add(Cell->GetGuid(), InWorldPartition)
277   Если (TSet<IWorldPartitionHLODObject*>* StandaloneHLODObjects = StandaloneHLODObjectsReferencingUnloadedCells.Find(Cell->GetGuid()))
279     Перебор — for (IWorldPartitionHLODObject* HLODObject : (*StandaloneHLODObjects))
281       Вызывает CellData.LoadedHLODs.Add(HLODObject)
282       Вызывает HLODObject->SetVisibility(UWorldPartitionHLODRuntimeSubsystem::WorldPartitionHLODEnabled && !CellData.bIsCellVisible)
283       Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Attached Standalone HLOD %ls to cell %ls", *HLODObject->GetHLODNameOrLabel(), *Cell->GetGuid().ToString())
285     Вызывает StandaloneHLODObjectsReferencingUnloadedCells.Remove(Cell->GetGuid())
288 Возвращает true
```

<a id="sym-1362345"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnWorldPartitionUninitialized

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 294 · function

```
void UWorldPartitionHLODRuntimeSubsystem::OnWorldPartitionUninitialized(UWorldPartition * InWorldPartition)
```

AST · строки 294–333

```
296 Если (InWorldPartition && InWorldPartition->IsStreamingEnabled())
298   Вызывает check(WorldPartitionsHLODRuntimeData.Contains(InWorldPartition))
300   Объявляет — FWorldPartitionHLODRuntimeData& WorldPartitionHLODRuntimeData = WorldPartitionsHLODRuntimeData.FindChecked(InWorldPartition);
302   Если (InWorldPartition->HasStandaloneHLOD())
304     Перебор — for (const TPair<FGuid, FCellData>& It : WorldPartitionHLODRuntimeData.CellsData)
306       Объявляет — const FCellData& CellData = It.Value;
307       Объявляет — FGuid CellGuid = It.Key;
309       Вызывает StandaloneHLODCellToWorldPartitionMap.Remove(CellGuid)
311       Перебор — for (IWorldPartitionHLODObject* HLODObject : CellData.LoadedHLODs)
313         Если (HLODObject->IsStandalone())
315           Вызывает StandaloneHLODObjectsReferencingUnloadedCells.FindOrAdd(CellGuid).Add(HLODObject)
316           Вызывает HLODObject->SetVisibility(UWorldPartitionHLODRuntimeSubsystem::WorldPartitionHLODEnabled)
317           Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Detached Standalone HLOD %ls from cell %ls", *HLODObject->GetHLODNameOrLabel(), *CellGuid.ToString())
323   Ветка препроцессора — #if !NO_LOGGING
324     Вызывает InWorldPartition->RuntimeHash->ForEachStreamingCells([&WorldPartitionHLODRuntimeData](const UWorldPartitionRuntimeCell* Cell) { UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Unregistering cell %ls - %ls", *Cell->GetGuid().ToString(), *Cell->GetDebugName()); return true; })
331   Вызывает WorldPartitionsHLODRuntimeData.Remove(InWorldPartition)
```

<a id="sym-1362346"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnWorldPartitionUninitialized::__anoneea9bc390302

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 325 · function

```
UWorldPartitionHLODRuntimeSubsystem::OnWorldPartitionUninitialized::__anoneea9bc390302(const UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 325–328

```
324 Захват лямбды — [&WorldPartitionHLODRuntimeData]
326 Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Unregistering cell %ls - %ls", *Cell->GetGuid().ToString(), *Cell->GetDebugName())
327 Возвращает true
```

<a id="sym-1362347"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnExternalStreamingObjectInjected

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 335 · function

```
void UWorldPartitionHLODRuntimeSubsystem::OnExternalStreamingObjectInjected(URuntimeHashExternalStreamingObjectBase * ExternalStreamingObject)
```

AST · строки 335–348

```
337 Объявляет — UWorldPartition* OwnerPartition = ExternalStreamingObject->GetOuterWorld()->GetWorldPartition();
338 Объявляет — FWorldPartitionHLODRuntimeData* WorldPartitionHLODRuntimeData = WorldPartitionsHLODRuntimeData.Find(OwnerPartition);
339 Если (WorldPartitionHLODRuntimeData)
341   Вызывает ExternalStreamingObject->ForEachStreamingCells([WorldPartitionHLODRuntimeData](const UWorldPartitionRuntimeCell& Cell) { UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Registering external cell %ls - %ls", *Cell.GetGuid().ToString(), *Cell.GetDebugName()); WorldPartitionHLODRuntimeData->CellsData.Emplace(Cell.GetGuid()); return true; })
```

<a id="sym-1362348"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnExternalStreamingObjectInjected::__anoneea9bc390402

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 342 · function

```
UWorldPartitionHLODRuntimeSubsystem::OnExternalStreamingObjectInjected::__anoneea9bc390402(const UWorldPartitionRuntimeCell& Cell)
```

Лямбда AST · строки 342–346

```
341 Захват лямбды — [WorldPartitionHLODRuntimeData]
343 Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Registering external cell %ls - %ls", *Cell.GetGuid().ToString(), *Cell.GetDebugName())
344 Вызывает WorldPartitionHLODRuntimeData->CellsData.Emplace(Cell.GetGuid())
345 Возвращает true
```

<a id="sym-1362349"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnExternalStreamingObjectRemoved

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 350 · function

```
void UWorldPartitionHLODRuntimeSubsystem::OnExternalStreamingObjectRemoved(URuntimeHashExternalStreamingObjectBase * ExternalStreamingObject)
```

AST · строки 350–363

```
352 Объявляет — UWorldPartition* OwnerPartition = ExternalStreamingObject->GetOuterWorld()->GetWorldPartition();
353 Объявляет — FWorldPartitionHLODRuntimeData* WorldPartitionHLODRuntimeData = WorldPartitionsHLODRuntimeData.Find(OwnerPartition);
354 Если (WorldPartitionHLODRuntimeData)
356   Вызывает ExternalStreamingObject->ForEachStreamingCells([WorldPartitionHLODRuntimeData](const UWorldPartitionRuntimeCell& Cell) { UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Unregistering external cell %ls - %ls", *Cell.GetGuid().ToString(), *Cell.GetDebugName()); WorldPartitionHLODRuntimeData->CellsData.Remove(Cell.GetGuid()); return true; })
```

<a id="sym-1362350"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnExternalStreamingObjectRemoved::__anoneea9bc390502

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 357 · function

```
UWorldPartitionHLODRuntimeSubsystem::OnExternalStreamingObjectRemoved::__anoneea9bc390502(const UWorldPartitionRuntimeCell& Cell)
```

Лямбда AST · строки 357–361

```
356 Захват лямбды — [WorldPartitionHLODRuntimeData]
358 Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Unregistering external cell %ls - %ls", *Cell.GetGuid().ToString(), *Cell.GetDebugName())
359 Вызывает WorldPartitionHLODRuntimeData->CellsData.Remove(Cell.GetGuid())
360 Возвращает true
```

<a id="sym-1362351"></a>

## UWorldPartitionHLODRuntimeSubsystem::GetCellData

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 365 · function

```
const UWorldPartitionHLODRuntimeSubsystem::FCellData * UWorldPartitionHLODRuntimeSubsystem::GetCellData(const UWorldPartitionRuntimeCell * InCell) const
```

AST · строки 365–368

```
367 Возвращает const_cast<UWorldPartitionHLODRuntimeSubsystem*>(this)->GetCellData(InCell)
```

<a id="sym-1362352"></a>

## UWorldPartitionHLODRuntimeSubsystem::GetCellData

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 370 · function

```
UWorldPartitionHLODRuntimeSubsystem::FCellData * UWorldPartitionHLODRuntimeSubsystem::GetCellData(const UWorldPartitionRuntimeCell * InCell)
```

AST · строки 370–384

```
372 Объявляет — const UWorldPartition* WorldPartition = InCell->GetOuterWorld()->GetWorldPartition();
373 Если (WorldPartition)
375   Объявляет — FWorldPartitionHLODRuntimeData* WorldPartitionHLODRuntimeData = WorldPartitionsHLODRuntimeData.Find(WorldPartition);
376   Если (WorldPartitionHLODRuntimeData)
378     Вызывает check(WorldPartition->IsStreamingEnabled())
379     Возвращает WorldPartitionHLODRuntimeData->CellsData.Find(InCell->GetGuid())
383 Возвращает nullptr
```

<a id="sym-1362353"></a>

## UWorldPartitionHLODRuntimeSubsystem::GetCellData

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 386 · function

```
UWorldPartitionHLODRuntimeSubsystem::FCellData * UWorldPartitionHLODRuntimeSubsystem::GetCellData(IWorldPartitionHLODObject * InWorldPartitionHLOD)
```

AST · строки 386–401

```
388 Объявляет — const UWorldPartition* WorldPartition = FHLODRuntimeSubsystem::GetWorldPartition(InWorldPartitionHLOD);
389 Если (WorldPartition)
391   Объявляет — FWorldPartitionHLODRuntimeData* WorldPartitionHLODRuntimeData = WorldPartitionsHLODRuntimeData.Find(WorldPartition);
392   Если (WorldPartitionHLODRuntimeData)
394     Вызывает check(WorldPartition->IsStreamingEnabled())
395     Объявляет — const FGuid CellGuid = InWorldPartitionHLOD->GetSourceCellGuid();
396     Возвращает WorldPartitionHLODRuntimeData->CellsData.Find(CellGuid)
400 Возвращает nullptr
```

<a id="sym-1362354"></a>

## UWorldPartitionHLODRuntimeSubsystem::GetCellData

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 403 · function

```
UWorldPartitionHLODRuntimeSubsystem::FCellData * UWorldPartitionHLODRuntimeSubsystem::GetCellData(const UWorldPartition * InWorldPartition,const FGuid & InCellGuid)
```

AST · строки 403–416

```
405 Если (InWorldPartition)
407   Объявляет — FWorldPartitionHLODRuntimeData* WorldPartitionHLODRuntimeData = WorldPartitionsHLODRuntimeData.Find(InWorldPartition);
408   Если (WorldPartitionHLODRuntimeData)
410     Вызывает check(InWorldPartition->IsStreamingEnabled())
411     Возвращает WorldPartitionHLODRuntimeData->CellsData.Find(InCellGuid)
415 Возвращает nullptr
```

<a id="sym-1362355"></a>

## UWorldPartitionHLODRuntimeSubsystem::GetHLODObjectsForCell

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 418 · function

```
const TArray<IWorldPartitionHLODObject * > & UWorldPartitionHLODRuntimeSubsystem::GetHLODObjectsForCell(const UWorldPartitionRuntimeCell * InCell) const
```

Границы Ctags · строки 418–428

```
420 Если (const FCellData* CellData = GetCellData(InCell))
422   Возвращает CellData->LoadedHLODs
426 Объявляет — static const TArray<IWorldPartitionHLODObject*> DummyArray;
427 Возвращает DummyArray
```

<a id="sym-1362356"></a>

## UWorldPartitionHLODRuntimeSubsystem::RegisterHLODObject

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 430 · function

```
void UWorldPartitionHLODRuntimeSubsystem::RegisterHLODObject(IWorldPartitionHLODObject * InWorldPartitionHLOD)
```

AST · строки 430–533

```
432 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionHLODRuntimeSubsystem::RegisterHLODObject)
434 Если (InWorldPartitionHLOD->IsCustomHLOD())
436   Если (const UWorldPartition* WorldPartition = FHLODRuntimeSubsystem::GetWorldPartition(InWorldPartitionHLOD))
438     Если (const FGuid* CustomHLODSourceCellGuidPtr = WorldPartition->RuntimeHash->GetCustomHLODActorSourceCellOverride(InWorldPartitionHLOD->GetCustomHLODGuid()))
440       Объявляет — FGuid CustomHLODSourceCellGuid = *CustomHLODSourceCellGuidPtr;
441       Если (FCellData* CustomHLODSourceCellData = GetCellData(WorldPartition, CustomHLODSourceCellGuid))
444         Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Registering Custom HLOD %ls for overriden source cell '%ls'", *InWorldPartitionHLOD->GetHLODNameOrLabel(), *CustomHLODSourceCellGuid.ToString())
446         Вызывает CustomHLODSourceCellData->LoadedHLODs.Add(InWorldPartitionHLOD)
447         Вызывает InWorldPartitionHLOD->SetVisibility(UWorldPartitionHLODRuntimeSubsystem::WorldPartitionHLODEnabled && !CustomHLODSourceCellData->bIsCellVisible)
449       Иначе
451         Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Log, "Override source cell '%ls' not found for Custom HLOD actor %ls", *CustomHLODSourceCellGuid.ToString(), *InWorldPartitionHLOD->GetHLODNameOrLabel())
454     Иначе
456       Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Log, "Override source cell not found for Custom HLOD actor %ls", *InWorldPartitionHLOD->GetHLODNameOrLabel())
460 Иначе
460   Если (FCellData* SourceCellData = GetCellData(InWorldPartitionHLOD))
462     Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Registering HLOD %ls for cell %ls", *InWorldPartitionHLOD->GetHLODNameOrLabel(), *InWorldPartitionHLOD->GetSourceCellGuid().ToString())
465     Вызывает SourceCellData->LoadedHLODs.Add(InWorldPartitionHLOD)
466     Вызывает InWorldPartitionHLOD->SetVisibility(UWorldPartitionHLODRuntimeSubsystem::WorldPartitionHLODEnabled && !SourceCellData->bIsCellVisible)
468   Иначе
468     Если (InWorldPartitionHLOD->IsStandalone())
470       Объявляет — const UWorldPartition* WorldPartition = FHLODRuntimeSubsystem::GetWorldPartition(InWorldPartitionHLOD);
474       Если (const FGuid* StandaloneHLODSourceCellsGuidPtr = WorldPartition->RuntimeHash->GetStandaloneHLODActorSourceCellOverride(InWorldPartitionHLOD->GetStandaloneHLODGuid()))
477         Объявляет — FGuid StandaloneHLODSourceCellGuid = *StandaloneHLODSourceCellsGuidPtr;
478         Если (FCellData* StandaloneHLODSourceCellData = GetCellData(WorldPartition, StandaloneHLODSourceCellGuid))
481           Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Registering Standalone HLOD %ls for overriden source cell '%ls'", *InWorldPartitionHLOD->GetHLODNameOrLabel(), *StandaloneHLODSourceCellGuid.ToString())
483           Вызывает StandaloneHLODSourceCellData->LoadedHLODs.Add(InWorldPartitionHLOD)
484           Вызывает InWorldPartitionHLOD->SetVisibility(UWorldPartitionHLODRuntimeSubsystem::WorldPartitionHLODEnabled && !StandaloneHLODSourceCellData->bIsCellVisible)
486         Иначе
490           Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Registering Standalone HLOD %ls referencing currently not loaded overriden source cell '%ls'", *InWorldPartitionHLOD->GetHLODNameOrLabel(), *StandaloneHLODSourceCellGuid.ToString())
492           Объявляет — TSet<IWorldPartitionHLODObject*>& StandaloneHLODs = StandaloneHLODObjectsReferencingUnloadedCells.FindOrAdd(StandaloneHLODSourceCellGuid);
493           Вызывает StandaloneHLODs.Add(InWorldPartitionHLOD)
494           Вызывает InWorldPartitionHLOD->SetVisibility(UWorldPartitionHLODRuntimeSubsystem::WorldPartitionHLODEnabled)
497       Иначе
497         Если (TObjectPtr<UWorldPartition>* StandaloneWorldPartitionPtr = StandaloneHLODCellToWorldPartitionMap.Find(InWorldPartitionHLOD->GetSourceCellGuid()))
499           Объявляет — UWorldPartition* StandaloneWorldPartition = *StandaloneWorldPartitionPtr;
500           Если (FCellData* StandaloneHLODSourceCellData = GetCellData(StandaloneWorldPartition, InWorldPartitionHLOD->GetSourceCellGuid()))
503             Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Registering Standalone HLOD %ls for Standalone LI source cell '%ls'", *InWorldPartitionHLOD->GetHLODNameOrLabel(), *InWorldPartitionHLOD->GetSourceCellGuid().ToString())
505             Вызывает StandaloneHLODSourceCellData->LoadedHLODs.Add(InWorldPartitionHLOD)
506             Вызывает InWorldPartitionHLOD->SetVisibility(UWorldPartitionHLODRuntimeSubsystem::WorldPartitionHLODEnabled && !StandaloneHLODSourceCellData->bIsCellVisible)
509         Иначе
513           Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Registering Standalone HLOD %ls referencing currently not loaded cell '%ls'", *InWorldPartitionHLOD->GetHLODNameOrLabel(), *InWorldPartitionHLOD->GetSourceCellGuid().ToString())
515           Объявляет — TSet<IWorldPartitionHLODObject*>& StandaloneHLODs = StandaloneHLODObjectsReferencingUnloadedCells.FindOrAdd(InWorldPartitionHLOD->GetSourceCellGuid());
516           Вызывает StandaloneHLODs.Add(InWorldPartitionHLOD)
517           Вызывает InWorldPartitionHLOD->SetVisibility(UWorldPartitionHLODRuntimeSubsystem::WorldPartitionHLODEnabled)
520     Иначе
522       Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Found HLOD %ls referencing nonexistent cell '%ls'", *InWorldPartitionHLOD->GetHLODNameOrLabel(), *InWorldPartitionHLOD->GetSourceCellGuid().ToString())
523       Вызывает InWorldPartitionHLOD->SetVisibility(false)
525       Ветка препроцессора — #if !UE_BUILD_SHIPPING
526         Вызывает OutdatedHLODObjects.Add(InWorldPartitionHLOD)
530 Вызывает RemoveHLODObjectFromWarmup(InWorldPartitionHLOD)
532 Вызывает HLODObjectRegisteredEvent.Broadcast(InWorldPartitionHLOD)
```

<a id="sym-1362357"></a>

## UWorldPartitionHLODRuntimeSubsystem::UnregisterHLODObject

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 535 · function

```
void UWorldPartitionHLODRuntimeSubsystem::UnregisterHLODObject(IWorldPartitionHLODObject * InWorldPartitionHLOD)
```

AST · строки 535–621

```
537 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionHLODRuntimeSubsystem::UnregisterHLODObject)
539 Если (InWorldPartitionHLOD->IsCustomHLOD())
541   Если (const UWorldPartition* WorldPartition = FHLODRuntimeSubsystem::GetWorldPartition(InWorldPartitionHLOD))
543     Если (const FGuid* CustomHLODSourceCellGuidPtr = WorldPartition->RuntimeHash->GetCustomHLODActorSourceCellOverride(InWorldPartitionHLOD->GetCustomHLODGuid()))
545       Объявляет — const FGuid CustomHLODSourceCellGuid = *CustomHLODSourceCellGuidPtr;
546       Если (FCellData* CustomHLODSourceCellData = GetCellData(WorldPartition, CustomHLODSourceCellGuid))
549         Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Unregistering Custom HLOD %ls for overriden source cell %ls", *InWorldPartitionHLOD->GetHLODNameOrLabel(), *CustomHLODSourceCellGuid.ToString())
551         Вызывает verify(CustomHLODSourceCellData->LoadedHLODs.Remove(InWorldPartitionHLOD))
556 Иначе
556   Если (FCellData* CellData = GetCellData(InWorldPartitionHLOD))
558     Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Unregistering HLOD %ls for cell %ls", *InWorldPartitionHLOD->GetHLODNameOrLabel(), *InWorldPartitionHLOD->GetSourceCellGuid().ToString())
560     Вызывает verify(CellData->LoadedHLODs.Remove(InWorldPartitionHLOD))
562   Иначе
562     Если (InWorldPartitionHLOD->IsStandalone())
564       Объявляет — const UWorldPartition* WorldPartition = FHLODRuntimeSubsystem::GetWorldPartition(InWorldPartitionHLOD);
567       Если (const FGuid* SourceCellGuidPtr = WorldPartition->RuntimeHash->GetStandaloneHLODActorSourceCellOverride(InWorldPartitionHLOD->GetStandaloneHLODGuid()))
570         Объявляет — const FGuid SourceCellGuid = *SourceCellGuidPtr;
571         Если (FCellData* SourceCellData = GetCellData(WorldPartition, SourceCellGuid))
574           Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Unregistering Standalone HLOD %ls for overriden source cell %ls", *InWorldPartitionHLOD->GetHLODNameOrLabel(), *SourceCellGuid.ToString())
576           Вызывает verify(SourceCellData->LoadedHLODs.Remove(InWorldPartitionHLOD))
578         Иначе
581           Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Unregistering Standalone HLOD %ls for currently not loaded overriden source cell %ls", *InWorldPartitionHLOD->GetHLODNameOrLabel(), *SourceCellGuid.ToString())
583           Если (TSet<IWorldPartitionHLODObject*>* StandaloneHLODActorsPtr = StandaloneHLODObjectsReferencingUnloadedCells.Find(SourceCellGuid))
585             Вызывает verify(StandaloneHLODActorsPtr->Remove(InWorldPartitionHLOD))
589       Иначе
589         Если (TObjectPtr<UWorldPartition>* StandaloneWorldPartitionPtr = StandaloneHLODCellToWorldPartitionMap.Find(InWorldPartitionHLOD->GetSourceCellGuid()))
591           Объявляет — UWorldPartition* StandaloneWorldPartition = *StandaloneWorldPartitionPtr;
592           Если (FCellData* SourceCellData = GetCellData(StandaloneWorldPartition, InWorldPartitionHLOD->GetSourceCellGuid()))
595             Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Unregistering Standalone HLOD %ls for Standalone LI source cell %ls", *InWorldPartitionHLOD->GetHLODNameOrLabel(), *InWorldPartitionHLOD->GetSourceCellGuid().ToString())
597             Вызывает verify(SourceCellData->LoadedHLODs.Remove(InWorldPartitionHLOD))
600         Иначе
603           Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Unregistering Standalone HLOD %ls for currently not loaded cell %ls", *InWorldPartitionHLOD->GetHLODNameOrLabel(), *InWorldPartitionHLOD->GetSourceCellGuid().ToString())
605           Если (TSet<IWorldPartitionHLODObject*>* StandaloneHLODActorsPtr = StandaloneHLODObjectsReferencingUnloadedCells.Find(InWorldPartitionHLOD->GetSourceCellGuid()))
607             Вызывает verify(StandaloneHLODActorsPtr->Remove(InWorldPartitionHLOD))
611     Иначе
613       Ветка препроцессора — #if !UE_BUILD_SHIPPING
614         Вызывает OutdatedHLODObjects.Remove(InWorldPartitionHLOD)
618 Вызывает RemoveHLODObjectFromWarmup(InWorldPartitionHLOD)
620 Вызывает HLODObjectUnregisteredEvent.Broadcast(InWorldPartitionHLOD)
```

<a id="sym-1362358"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnCellShown

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 623 · function

```
void UWorldPartitionHLODRuntimeSubsystem::OnCellShown(const UWorldPartitionRuntimeCell * InCell)
```

AST · строки 623–640

```
625 Если (FCellData* CellData = GetCellData(InCell))
627   Записывает в CellData->bIsCellVisible значение true
629   Если (!CellData->LoadedHLODs.IsEmpty())
631     Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Cell shown - %ls - hiding %d HLOD objects", *InCell->GetGuid().ToString(), CellData->LoadedHLODs.Num())
633     Перебор — for (IWorldPartitionHLODObject* HLODObject : CellData->LoadedHLODs)
635       Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "\t\t* %ls", *HLODObject->GetHLODNameOrLabel())
636       Вызывает HLODObject->SetVisibility(false)
```

<a id="sym-1362359"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnCellHidden

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 642 · function

```
void UWorldPartitionHLODRuntimeSubsystem::OnCellHidden(const UWorldPartitionRuntimeCell * InCell)
```

AST · строки 642–661

```
644 Если (FCellData* CellData = GetCellData(InCell))
646   Записывает в CellData->bIsCellVisible значение false
648   Если (!CellData->LoadedHLODs.IsEmpty())
650     Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "Cell hidden - %ls - showing %d HLOD objects", *InCell->GetGuid().ToString(), CellData->LoadedHLODs.Num())
652     Перебор — for (IWorldPartitionHLODObject* HLODObject : CellData->LoadedHLODs)
654       Вызывает UE_LOGF(LogHLODRuntimeSubsystem, Verbose, "\t\t* %ls", *HLODObject->GetHLODNameOrLabel())
655       Вызывает HLODObject->SetVisibility(UWorldPartitionHLODRuntimeSubsystem::WorldPartitionHLODEnabled)
657       Вызывает RemoveHLODObjectFromWarmup(HLODObject)
```

<a id="sym-1362360"></a>

## PrepareVTRequests

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 663 · function

```
void PrepareVTRequests(TMap<UMaterialInterface *,float> & InOutVTRequests,UMaterialInterface * InMaterialInterface,float InPixelSize)
```

AST · строки 663–679

```
665 Вызывает check(InMaterialInterface)
667 Объявляет — float PixelSize = InPixelSize;
670 Обновляет PixelSize операцией *= с CVarHLODWarmupVTScaleFactor.GetValueOnAnyThread()
673 Записывает в PixelSize значение FMath::Min(PixelSize, CVarHLODWarmupVTSizeClamp.GetValueOnAnyThread())
677 Объявляет — float& CurrentMaxPixel = InOutVTRequests.FindOrAdd(InMaterialInterface);
678 Записывает в CurrentMaxPixel значение FMath::Max(CurrentMaxPixel, PixelSize)
```

<a id="sym-1362361"></a>

## PrepareNaniteRequests

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 681 · function

```
void PrepareNaniteRequests(TMap<Nanite::FResources *,int32> & InOutNaniteRequests,UStaticMesh * InStaticMesh,int32 InNumFramesUntilRender)
```

AST · строки 681–690

```
683 Вызывает check(InStaticMesh)
685 Если (InStaticMesh->HasValidNaniteData())
687   Объявляет — int32& NumFramesUntilRender = InOutNaniteRequests.FindOrAdd(InStaticMesh->GetRenderData()->NaniteResourcesPtr.Get());
688   Записывает в NumFramesUntilRender значение FMath::Max(InNumFramesUntilRender, 1)
```

<a id="sym-1362362"></a>

## UWorldPartitionHLODRuntimeSubsystem::AddHLODObjectToWarmup

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 692 · function

```
UWorldPartitionHLODRuntimeSubsystem::FWorldPartitionHLODWarmupState & UWorldPartitionHLODRuntimeSubsystem::AddHLODObjectToWarmup(IWorldPartitionHLODObject * InHLODObject)
```

Границы Ctags · строки 692–709

```
694 Объявляет — UWorldPartitionHLODRuntimeSubsystem::FWorldPartitionHLODWarmupState& WarmupState = HLODObjectsToWarmup.FindOrAdd(InHLODObject);
698 Объявляет — ULevel* HLODLevel = InHLODObject->GetHLODLevel();
699 Вызывает check(HLODLevel)
700 Объявляет — FHLODLevelState& LevelState = HLODLevelWarmupStates.FindOrAdd(HLODLevel);
701 Если (!LevelState.OnCleanupLevelDelegateHandle.IsValid())
703   Вызывает check(LevelState.HLODObjectsWarmingUp.IsEmpty())
704   Записывает в LevelState.OnCleanupLevelDelegateHandle значение HLODLevel->OnCleanupLevel.AddUObject(this, &UWorldPartitionHLODRuntimeSubsystem::OnCleanupLevel, HLODLevel)
706 Вызывает LevelState.HLODObjectsWarmingUp.Add(InHLODObject)
708 Возвращает WarmupState
```

<a id="sym-1362363"></a>

## UWorldPartitionHLODRuntimeSubsystem::RemoveHLODObjectFromWarmup

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 711 · function

```
void UWorldPartitionHLODRuntimeSubsystem::RemoveHLODObjectFromWarmup(IWorldPartitionHLODObject * InHLODObject)
```

AST · строки 711–738

```
713 Объявляет — const FSetElementId ElementId = HLODObjectsToWarmup.FindId(InHLODObject);
714 Если (ElementId.IsValidId())
716   Объявляет — FWorldPartitionHLODWarmupState& WarmupState = HLODObjectsToWarmup.Get(ElementId).Value;
718   Объявляет — ULevel* HLODLevel = InHLODObject->GetHLODLevel();
720   Объявляет — const FSetElementId LevelElementId = HLODLevelWarmupStates.FindId(HLODLevel);
721   Вызывает check(LevelElementId.IsValidId())
723   Объявляет — TPair<ULevel*, FHLODLevelState>& LevelStatePair = HLODLevelWarmupStates.Get(LevelElementId);
724   Объявляет — FHLODLevelState& LevelState = LevelStatePair.Value;
726   Объявляет — const int32 NumRemoved = LevelState.HLODObjectsWarmingUp.Remove(InHLODObject);
727   Вызывает check(NumRemoved == 1)
729   Если (LevelState.HLODObjectsWarmingUp.IsEmpty())
731     Вызывает check(LevelState.OnCleanupLevelDelegateHandle.IsValid())
732     Вызывает HLODLevel->OnCleanupLevel.Remove(LevelState.OnCleanupLevelDelegateHandle)
733     Вызывает HLODLevelWarmupStates.Remove(LevelElementId)
736   Вызывает HLODObjectsToWarmup.Remove(ElementId)
```

<a id="sym-1362364"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnCleanupLevel

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 740 · function

```
void UWorldPartitionHLODRuntimeSubsystem::OnCleanupLevel(ULevel * InLevel)
```

AST · строки 740–750

```
742 Объявляет — FHLODLevelState LevelState = HLODLevelWarmupStates.FindAndRemoveChecked(InLevel);
744 Перебор — for (IWorldPartitionHLODObject* HLODObject : LevelState.HLODObjectsWarmingUp)
746   Вызывает HLODObjectsToWarmup.FindAndRemoveChecked(HLODObject)
749 Вызывает InLevel->OnCleanupLevel.Remove(LevelState.OnCleanupLevelDelegateHandle)
```

<a id="sym-1362365"></a>

## UWorldPartitionHLODRuntimeSubsystem::PrepareToWarmup

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 752 · function

```
bool UWorldPartitionHLODRuntimeSubsystem::PrepareToWarmup(const UWorldPartitionRuntimeCell * InCell,IWorldPartitionHLODObject * InHLODObject)
```

AST с фрагментами · строки 752–789

```
754 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionHLODRuntimeSubsystem::PrepareToWarmup)
756 Объявляет — bool bHLODObjectNeedsWarmUp = false;
758 Если (InHLODObject->DoesRequireWarmup())
760   Объявляет — FWorldPartitionHLODWarmupState& WarmupState = AddHLODObjectToWarmup(InHLODObject);
763   Объявляет — const bool bResetWarmup = WarmupState.WarmupLastRequestedFrame == INDEX_NONE || (WarmupState.WarmupLastRequestedFrame + 1) < GFrameNumber;
766   Если (bResetWarmup)
768     Записывает в WarmupState.WarmupCallsUntilReady значение CVarHLODWarmupNumFrames.GetValueOnGameThread()
769     Записывает в WarmupState.WarmupBounds значение InCell->GetContentBounds()
772     Объявляет — const UWorldPartition* WorldPartition = InCell->GetOuterWorld()->GetWorldPartition();
773     Если (ensure(WorldPartition) && !WorldPartition->IsMainWorldPartition())
775       Записывает в WarmupState.WarmupBounds значение WarmupState.WarmupBounds.TransformBy(WorldPartition->GetInstanceTransform())
778   Иначе
778     Если (WarmupState.WarmupCallsUntilReady != 0)
781       Операция — WarmupState.WarmupCallsUntilReady--
784   Записывает в bHLODObjectNeedsWarmUp значение WarmupState.WarmupCallsUntilReady != 0
785   Записывает в WarmupState.WarmupLastRequestedFrame значение GFrameNumber
788 Возвращает bHLODObjectNeedsWarmUp
```

<a id="sym-1362366"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnCVarsChanged

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 791 · function

```
void UWorldPartitionHLODRuntimeSubsystem::OnCVarsChanged()
```

AST · строки 791–794

```
793 Записывает в bCachedShouldPerformWarmup значение ShouldPerformWarmup()
```

<a id="sym-1362367"></a>

## UWorldPartitionHLODRuntimeSubsystem::ShouldPerformWarmup

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 796 · function

```
bool UWorldPartitionHLODRuntimeSubsystem::ShouldPerformWarmup() const
```

AST · строки 796–812

```
799 Если (!FHLODRuntimeSubsystem::bWarmupEnabled)
801   Возвращает false
805 Объявляет — const bool bIsDedicatedServer = GetWorld()->GetNetMode() == NM_DedicatedServer;
806 Если (bIsDedicatedServer)
808   Возвращает false
811 Возвращает true
```

<a id="sym-1362368"></a>

## UWorldPartitionHLODRuntimeSubsystem::ShouldPerformWarmupForCell

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 814 · function

```
bool UWorldPartitionHLODRuntimeSubsystem::ShouldPerformWarmupForCell(const UWorldPartitionRuntimeCell * InCell) const
```

AST · строки 814–839

```
816 Если (!bCachedShouldPerformWarmup)
818   Возвращает false
821 Объявляет — const UWorld* World = GetWorld();
824 Объявляет — const bool bIsInBlockingLoading = World->GetIsInBlockTillLevelStreamingCompleted();
825 Если (bIsInBlockingLoading)
827   Возвращает false
831 Объявляет — const ULevel* CellLevel = InCell->GetLevel();
832 Объявляет — const bool bCurrentlyProcessingLevel = World->IsLevelMakingVisible(CellLevel) || World->IsLevelMakingInvisible(CellLevel);
833 Если (bCurrentlyProcessingLevel)
835   Возвращает false
838 Возвращает true
```

<a id="sym-1362369"></a>

## UWorldPartitionHLODRuntimeSubsystem::CanMakeVisible

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 841 · function

```
bool UWorldPartitionHLODRuntimeSubsystem::CanMakeVisible(const UWorldPartitionRuntimeCell * InCell)
```

AST с фрагментами · строки 841–863

```
843 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionHLODRuntimeSubsystem::CanMakeVisible)
845 Если (!ShouldPerformWarmupForCell(InCell))
847   Возвращает true
850 Объявляет — bool bCanMakeVisible = true;
853 Если (InCell->GetIsHLOD() && InCell->GetLevel())
855   Вызывает ForEachHLODObjectInCell(InCell, [&bCanMakeVisible, InCell, this](IWorldPartitionHLODObject* HLODObject) { const bool bHLODObjectNeedsWarmup = PrepareToWarmup(InCell, HLODObject); bCanMakeVisible &= !bHLODObjectNeedsWarmup; })
862 Возвращает bCanMakeVisible
```

<a id="sym-1362370"></a>

## UWorldPartitionHLODRuntimeSubsystem::CanMakeVisible::__anoneea9bc390602

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 856 · function

```
UWorldPartitionHLODRuntimeSubsystem::CanMakeVisible::__anoneea9bc390602(IWorldPartitionHLODObject* HLODObject)
```

Лямбда AST · строки 856–859

```
855 Захват лямбды — [&bCanMakeVisible, InCell, this]
857 Объявляет — const bool bHLODObjectNeedsWarmup = PrepareToWarmup(InCell, HLODObject);
858 Обновляет bCanMakeVisible операцией &= с !bHLODObjectNeedsWarmup
```

<a id="sym-1362371"></a>

## UWorldPartitionHLODRuntimeSubsystem::CanMakeInvisible

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 865 · function

```
bool UWorldPartitionHLODRuntimeSubsystem::CanMakeInvisible(const UWorldPartitionRuntimeCell * InCell)
```

AST с фрагментами · строки 865–887

```
867 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionHLODRuntimeSubsystem::CanMakeInvisible)
869 Если (!ShouldPerformWarmupForCell(InCell))
871   Возвращает true
874 Объявляет — bool bCanMakeInvisible = true;
877 Если (FCellData* CellData = GetCellData(InCell))
879   Перебор — for (IWorldPartitionHLODObject* HLODObject : CellData->LoadedHLODs)
881     Объявляет — const bool bHLODObjectNeedsWarmup = PrepareToWarmup(InCell, HLODObject);
882     Обновляет bCanMakeInvisible операцией &= с !bHLODObjectNeedsWarmup
886 Возвращает bCanMakeInvisible
```

<a id="sym-1362372"></a>

## UWorldPartitionHLODRuntimeSubsystem::GetForEachHLODObjectInCellEvent

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 889 · function

```
FWorldPartitionHLODForEachHLODObjectInCellEvent & UWorldPartitionHLODRuntimeSubsystem::GetForEachHLODObjectInCellEvent()
```

Границы Ctags · строки 889–892

```
891 Возвращает ForEachHLODObjectInCellEvent
```

<a id="sym-1362373"></a>

## UWorldPartitionHLODRuntimeSubsystem::ForEachHLODObjectInCell

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 894 · function

```
void UWorldPartitionHLODRuntimeSubsystem::ForEachHLODObjectInCell(const UWorldPartitionRuntimeCell * InCell,TFunction<void (IWorldPartitionHLODObject *)> InFunc)
```

AST · строки 894–908

```
896 Если (InCell->GetIsHLOD() && InCell->GetLevel())
898   Перебор — for (AActor* Actor : InCell->GetLevel()->Actors)
900     Если (AWorldPartitionHLOD* HLODActor = Cast<AWorldPartitionHLOD>(Actor))
902       Вызывает InFunc(HLODActor)
906   Вызывает ForEachHLODObjectInCellEvent.Broadcast(InCell, InFunc)
```

<a id="sym-1362374"></a>

## IsInView

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 910 · function

```
float IsInView(const FVector & BoundsOrigin,const FVector & BoundsExtent,const FSceneViewFamily & InViewFamily,bool bComputeScreenSize,float & MaxScreenSizePixels)
```

AST · строки 910–935

```
912 Записывает в MaxScreenSizePixels значение 0
915 Перебор — for (const FSceneView* View : InViewFamily.Views)
918   Если (View->ViewFrustum.IntersectBox(BoundsOrigin, BoundsExtent))
920     Если (bComputeScreenSize)
922       Объявляет — float ScreenDiameter = ComputeBoundsScreenSize(BoundsOrigin, BoundsExtent.Size(), *View);
923       Объявляет — float ScreenSizePixels = ScreenDiameter * View->ViewMatrices.GetScreenScale() * 2.0f;
925       Записывает в MaxScreenSizePixels значение FMath::Max(MaxScreenSizePixels, ScreenSizePixels)
927     Иначе
929       Возвращает true
934 Возвращает MaxScreenSizePixels > 0
```

<a id="sym-1362375"></a>

## MakeHLODRenderResourcesResident

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 937 · function

```
void MakeHLODRenderResourcesResident(TMap<UMaterialInterface *,float> & VTRequests,TMap<Nanite::FResources *,int32> & NaniteRequests,const FSceneViewFamily & InViewFamily)
```

AST · строки 937–961

```
939 Если (!VTRequests.IsEmpty() || !NaniteRequests.IsEmpty())
941   Вызывает ENQUEUE_RENDER_COMMAND(MakeHLODRenderResourcesResident)( [VTRequests = MoveTemp(VTRequests), NaniteRequests = MoveTemp(NaniteRequests), FeatureLevel = InViewFamily.GetFeatureLevel()](FRHICommandListImmediate& RHICmdList) { for (const TPair<UMaterialInterface*, float>& VTRequest : VTRequests) { UMaterialInterface* Material = VTRequest.Key; FMaterialRenderProxy* MaterialRenderProxy = Material->GetRenderProxy(); GetRendererModule().RequestVirtualTextureTiles(MaterialRenderProxy, FVector2D(VTRequest.Value, VTRequest.Value), FeatureLevel); } for (const TPair<Nanite::FResources*, int32> NaniteRequest : NaniteRequests) { const Nanite::FResources* NaniteResource = NaniteRequest.Key; const int32 NumFramesUntilRender = NaniteRequest.Value; GetRendererModule().PrefetchNaniteResource(NaniteResource, NumFramesUntilRender); } })
```

<a id="sym-1362376"></a>

## MakeHLODRenderResourcesResident::__anoneea9bc390702

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 943 · function

```
MakeHLODRenderResourcesResident::__anoneea9bc390702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 943–959

```
942 Захват лямбды — [VTRequests = MoveTemp(VTRequests), NaniteRequests = MoveTemp(NaniteRequests), FeatureLevel = InViewFamily.GetFeatureLevel()]
944 Перебор — for (const TPair<UMaterialInterface*, float>& VTRequest : VTRequests)
946   Объявляет — UMaterialInterface* Material = VTRequest.Key;
947   Объявляет — FMaterialRenderProxy* MaterialRenderProxy = Material->GetRenderProxy();
949   Вызывает GetRendererModule().RequestVirtualTextureTiles(MaterialRenderProxy, FVector2D(VTRequest.Value, VTRequest.Value), FeatureLevel)
952 Перебор — for (const TPair<Nanite::FResources*, int32> NaniteRequest : NaniteRequests)
954   Объявляет — const Nanite::FResources* NaniteResource = NaniteRequest.Key;
955   Объявляет — const int32 NumFramesUntilRender = NaniteRequest.Value;
957   Вызывает GetRendererModule().PrefetchNaniteResource(NaniteResource, NumFramesUntilRender)
```

<a id="sym-1362377"></a>

## UWorldPartitionHLODRuntimeSubsystem::OnBeginRenderViews

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODRuntimeSubsystem.cpp, строка 963 · function

```
void UWorldPartitionHLODRuntimeSubsystem::OnBeginRenderViews(const FSceneViewFamily & InViewFamily)
```

AST с фрагментами · строки 963–1024

```
965 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionHLODRuntimeSubsystem::OnBeginRenderViews)
967 Объявляет — TMap<UMaterialInterface*, float> VTRequests;
968 Объявляет — TMap<Nanite::FResources*, int32> NaniteRequests;
970 Объявляет — const bool bWarmupNanite = CVarHLODWarmupNanite.GetValueOnGameThread() != 0;
971 Объявляет — const bool bWarmupVT = CVarHLODWarmupVT.GetValueOnGameThread() != 0;
973 Цикл — for (FHLODWarmupStateMap::TIterator HLODObjectWarmupStateIt(HLODObjectsToWarmup); HLODObjectWarmupStateIt; ++HLODObjectWarmupStateIt)
975   Объявляет — const IWorldPartitionHLODObject* HLODObject = HLODObjectWarmupStateIt.Key();
976   Объявляет — FWorldPartitionHLODWarmupState& HLODWarmupState = HLODObjectWarmupStateIt.Value();
979   Объявляет — FVector BoundsOrigin;
980   Объявляет — FVector BoundsExtent;
981   Вызывает HLODWarmupState.WarmupBounds.GetCenterAndExtents(BoundsOrigin, BoundsExtent)
983   Объявляет — float ScreenSizePixels = 0;
984   Если (IsInView(BoundsOrigin, BoundsExtent, InViewFamily, bWarmupVT, ScreenSizePixels))
986     Перебор — for (UObject* AssetToWarmup : HLODObject->GetAssetsToWarmup())
988       Если (UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(AssetToWarmup))
990         Если (bWarmupVT)
992           Вызывает PrepareVTRequests(VTRequests, MaterialInterface, ScreenSizePixels)
996       Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(AssetToWarmup))
998         Если (bWarmupNanite)
1000           Если (HLODWarmupState.WarmupCallsUntilReady == CVarHLODWarmupNumFrames.GetValueOnGameThread())
1003             Вызывает PrepareNaniteRequests(NaniteRequests, StaticMesh, CVarHLODWarmupNumFrames.GetValueOnGameThread())
1005           Иначе
1005             Если (HLODWarmupState.WarmupCallsUntilReady == 0)
1008               Вызывает PrepareNaniteRequests(NaniteRequests, StaticMesh, 1)
1014     Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1015       Если (CVarHLODWarmupDebugDraw.GetValueOnAnyThread())
1017         Вызывает DrawDebugBox(HLODObject->GetHLODLevel()->GetWorld(), BoundsOrigin, BoundsExtent, HLODWarmupState.WarmupCallsUntilReady > 0 ? FColor::Yellow : FColor::Green, /*bPersistentLine*/ false, /*Lifetime*/ 0.5f)
1023 Вызывает MakeHLODRenderResourcesResident(VTRequests, NaniteRequests, InViewFamily)
```

<a id="sym-1362378"></a>

## UWorldPartitionHLODSourceActors::UWorldPartitionHLODSourceActors

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceActors.cpp, строка 13 · function

```
UWorldPartitionHLODSourceActors::UWorldPartitionHLODSourceActors(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-1362379"></a>

## UWorldPartitionHLODSourceActors::ComputeHLODHash

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceActors.cpp, строка 20 · function

```
void UWorldPartitionHLODSourceActors::ComputeHLODHash(FHLODHashBuilder & InHashBuilder) const
```

AST · строки 20–26

```
22 Если (HLODLayer)
24   Вызывает HLODLayer->ComputeHLODHash(InHashBuilder)
```

<a id="sym-1362380"></a>

## UWorldPartitionHLODSourceActors::SetHLODLayer

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceActors.cpp, строка 28 · function

```
void UWorldPartitionHLODSourceActors::SetHLODLayer(const UHLODLayer * InHLODLayer)
```

Выполняет присваивание HLODLayer из InHLODLayer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в HLODLayer значение InHLODLayer
```

<a id="sym-1362381"></a>

## UWorldPartitionHLODSourceActors::GetHLODLayer

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceActors.cpp, строка 33 · function

```
const UHLODLayer * UWorldPartitionHLODSourceActors::GetHLODLayer() const
```

AST · строки 33–36

```
35 Возвращает HLODLayer
```

<a id="sym-1362382"></a>

## UWorldPartitionHLODSourceActorsFromCell::UWorldPartitionHLODSourceActorsFromCell

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceActorsFromCell.cpp, строка 21 · function

```
UWorldPartitionHLODSourceActorsFromCell::UWorldPartitionHLODSourceActorsFromCell(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–24

```
22 Инициализирует — : Super(ObjectInitializer)
23 Пустое тело функции.
```

<a id="sym-1362383"></a>

## UWorldPartitionHLODSourceActorsFromCell::LoadSourceActors

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceActorsFromCell.cpp, строка 28 · function

```
bool UWorldPartitionHLODSourceActorsFromCell::LoadSourceActors(bool & bOutDirty,UWorld * TargetWorld) const
```

AST · строки 28–187

```
30 Вызывает UPackage::WaitForAsyncFileWrites()
32 Записывает в bOutDirty значение false
33 Вызывает DirtyDuplicateActorsToOriginalGuids.Reset()
34 Объявляет — AWorldPartitionHLOD* HLODActor = CastChecked<AWorldPartitionHLOD>(GetOuter());
35 Объявляет — UWorld* SourceWorld = HLODActor->GetWorld();
37 Объявляет — FLinkerInstancingContext InstancingContext;
38 Вызывает InstancingContext.AddTag(ULevel::DontLoadExternalObjectsTag)
39 Вызывает InstancingContext.AddTag(ULevel::DontLoadExternalFoldersTag)
42 Вызывает InstancingContext.SetSoftObjectPathRemappingEnabled(false)
44 Объявляет — UPackage* SourcePackage = SourceWorld->GetPackage();
45 Объявляет — UPackage* TargetPackage = TargetWorld->GetPackage();
47 Объявляет — FName SourcePackageName = SourcePackage->GetFName();
48 Объявляет — FName TargetPackageName = TargetPackage->GetFName();
49 Вызывает InstancingContext.AddPackageMapping(SourcePackageName, TargetPackageName)
51 Перебор — for (const FWorldPartitionRuntimeCellObjectMapping& CellObjectMapping : Actors)
53   Если (ContentBundlePaths::IsAContentBundlePath(CellObjectMapping.ContainerPackage.ToString()) || FExternalDataLayerHelper::IsExternalDataLayerPath(CellObjectMapping.ContainerPackage.ToString()))
56     Вызывает check(CellObjectMapping.ContainerPackage != CellObjectMapping.WorldPackage)
57     Объявляет — bool bIsContainerPackageAlreadyRemapped = InstancingContext.RemapPackage(CellObjectMapping.ContainerPackage) != CellObjectMapping.ContainerPackage;
58     Если (!bIsContainerPackageAlreadyRemapped)
60       Вызывает InstancingContext.AddPackageMapping(CellObjectMapping.ContainerPackage, TargetPackageName)
65 Объявляет — TArray<FWorldPartitionRuntimeCellObjectMapping> ActorsCopy = Actors;
68 Объявляет — TArray<AActor*> DirtySourceActors;
69 Цикл — for (TActorIterator<AWorldPartitionHLOD> It(SourceWorld); It; ++It)
71   Объявляет — AActor* SourceActor = *It;
72   Если (UPackage* SourceActorPackage = SourceActor->GetPackage())
74     Если (SourceActorPackage->IsDirty())
76       Объявляет — int32 Index = ActorsCopy.IndexOfByPredicate([UnsavedActorGuid = SourceActor->GetActorInstanceGuid()](FWorldPartitionRuntimeCellObjectMapping Actor) { return UnsavedActorGuid == Actor.ActorInstanceGuid; });
81       Если (Index != INDEX_NONE)
83         Вызывает DirtySourceActors.Add(SourceActor)
84         Вызывает ActorsCopy.RemoveAtSwap(Index)
90 Если (DirtySourceActors.Num())
92   Объявляет — UActorContainer* ActorContainer = NewObject<UActorContainer>(SourceWorld->PersistentLevel);
94   Перебор — for (AActor* DirtySourceActor : DirtySourceActors)
96     Вызывает DirtySourceActor->UObject::Rename(nullptr, ActorContainer, REN_DoNotDirty)
97     Вызывает ActorContainer->Actors.Add(DirtySourceActor->GetFName(), DirtySourceActor)
100   Объявляет — FObjectDuplicationParameters Parameters(ActorContainer, TargetWorld->PersistentLevel);
101   Записывает в Parameters.DestClass значение ActorContainer->GetClass()
102   Записывает в Parameters.FlagMask значение RF_AllFlags & ~(RF_MarkAsRootSet | RF_MarkAsNative | RF_HasExternalPackage)
103   Записывает в Parameters.InternalFlagMask значение EInternalObjectFlags_AllFlags
104   Вызывает Parameters.DuplicationSeed.Add(SourceWorld->PersistentLevel, TargetWorld->PersistentLevel)
106   Объявляет — UActorContainer* ActorContainerDup = (UActorContainer*)StaticDuplicateObjectEx(Parameters);
107   Вызывает check(ActorContainerDup)
109   Перебор — for (AActor* OriginalActor : DirtySourceActors)
111     Если (TObjectPtr<AActor>* DuplicateActorPtr = ActorContainerDup->Actors.Find(OriginalActor->GetFName()))
113       Вызывает DirtyDuplicateActorsToOriginalGuids.Add(*DuplicateActorPtr, OriginalActor->GetActorInstanceGuid())
114       Если (AWorldPartitionHLOD* DuplicatedHLODActor = Cast<AWorldPartitionHLOD>(DuplicateActorPtr->Get()))
116         Вызывает DuplicatedHLODActor->SetVisibility(true)
121   Перебор — for (TPair<FName, AActor*> Pair : ActorContainerDup->Actors)
123     Объявляет — AActor* DuplicatedActor = Pair.Value;
124     Вызывает DuplicatedActor->Rename(nullptr, TargetWorld->PersistentLevel, REN_DoNotDirty)
127   Перебор — for (AActor* DirtySourceActor : DirtySourceActors)
129     Вызывает DirtySourceActor->UObject::Rename(nullptr, SourceWorld->PersistentLevel, REN_DoNotDirty)
132   Вызывает ActorContainer->MarkAsGarbage()
133   Вызывает ActorContainerDup->MarkAsGarbage()
136 Объявляет — FWorldPartitionLevelHelper::FPackageReferencer PackageReferencer;
137 Объявляет — FWorldPartitionLevelHelper::FLoadActorsParams Params = FWorldPartitionLevelHelper::FLoadActorsParams() .SetOuterWorld(TargetWorld) .SetDestLevel(nullptr) .SetActorPackages(ActorsCopy) .SetPackageReferencer(&PackageReferencer) .SetCompletionCallback([&bOutDirty](bool bSucceeded) { bOutDirty = !bSucceeded; }) .SetLoadAsync(false) .SetInstancingContext(MoveTemp(InstancingContext)) .SetSilenceLoadFailures(true);
147 Если (FWorldPartitionLevelHelper::LoadActors(MoveTemp(Params)))
149   Объявляет — TSet<UPackage*> LevelPackagesMadeTransient;
150   Объявляет — TArray<UObject*> ActorsToResetLoaders;
151   Вызывает ActorsToResetLoaders.Reserve(ActorsCopy.Num())
152   Перебор — for (const FWorldPartitionRuntimeCellObjectMapping& ActorMapping : ActorsCopy)
154     Объявляет — AActor* Actor = FindObject<AActor>(nullptr, *ActorMapping.LoadedPath.ToString());
155     Если (Actor)
157       Вызывает ActorsToResetLoaders.Add(Actor)
160       Если (ULevel* ActorLevel = Actor->GetLevel())
162         Если (UPackage* ActorLevelPackage = ActorLevel->GetPackage())
164           Если (IsValid(ActorLevelPackage) && !ActorLevelPackage->HasAnyFlags(RF_Transient))
166             Вызывает ActorLevelPackage->SetFlags(RF_Transient)
167             Вызывает LevelPackagesMadeTransient.Add(ActorLevelPackage)
173   Вызывает ResetLoaders(ActorsToResetLoaders)
175   Объявляет — TArray<UPackage*> ModifiedPackages;
176   Вызывает FWorldPartitionLevelHelper::MoveExternalActorsToLevel(ActorsCopy, TargetWorld->PersistentLevel, ModifiedPackages)
178   Перебор — for (UPackage* Package : LevelPackagesMadeTransient)
180     Вызывает Package->ClearFlags(RF_Transient)
183   Возвращает true
186 Возвращает false
```

<a id="sym-1362384"></a>

## UWorldPartitionHLODSourceActorsFromCell::LoadSourceActors::__anon05e8b9770102

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceActorsFromCell.cpp, строка 77 · function

```
UWorldPartitionHLODSourceActorsFromCell::LoadSourceActors::__anon05e8b9770102(FWorldPartitionRuntimeCellObjectMapping Actor)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [UnsavedActorGuid = SourceActor->GetActorInstanceGuid()]
78 Возвращает UnsavedActorGuid == Actor.ActorInstanceGuid
```

<a id="sym-1362385"></a>

## UWorldPartitionHLODSourceActorsFromCell::LoadSourceActors::__anon05e8b9770202

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceActorsFromCell.cpp, строка 142 · function

```
UWorldPartitionHLODSourceActorsFromCell::LoadSourceActors::__anon05e8b9770202(bool bSucceeded)
```

Лямбда AST · строки 142–142

```
142 Захват лямбды — [&bOutDirty]
142 Записывает в bOutDirty значение !bSucceeded
```

<a id="sym-1362386"></a>

## UWorldPartitionHLODSourceActorsFromCell::GetSourceActorsHash

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceActorsFromCell.cpp, строка 189 · function

```
uint32 UWorldPartitionHLODSourceActorsFromCell::GetSourceActorsHash(const TArray<FWorldPartitionRuntimeCellObjectMapping> & InSourceActors)
```

AST · строки 189–200

```
191 Объявляет — TArray<FWorldPartitionRuntimeCellObjectMapping>& MutableSourceActors(const_cast<TArray<FWorldPartitionRuntimeCellObjectMapping>&>(InSourceActors));
193 Объявляет — FArchiveCrc32 Ar;
194 Перебор — for (FWorldPartitionRuntimeCellObjectMapping& Mapping : MutableSourceActors)
196   Операция — Ar << Mapping
199 Возвращает Ar.GetCrc()
```

<a id="sym-1362387"></a>

## UWorldPartitionHLODSourceActorsFromCell::IsHLODRelevant

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceActorsFromCell.cpp, строка 202 · function

```
bool UWorldPartitionHLODSourceActorsFromCell::IsHLODRelevant(AActor * InActor) const
```

AST · строки 202–211

```
204 Вызывает check(InActor)
205 Объявляет — const FGuid* OverrideGuid = DirtyDuplicateActorsToOriginalGuids.Find(InActor);
206 Объявляет — const FGuid& ActorInstanceGuid = OverrideGuid ? *OverrideGuid : InActor->GetActorInstanceGuid();
207 Возвращает !!Actors.FindByPredicate([&ActorInstanceGuid](const FWorldPartitionRuntimeCellObjectMapping& Actor) { return Actor.ActorInstanceGuid == ActorInstanceGuid; })
```

<a id="sym-1362388"></a>

## UWorldPartitionHLODSourceActorsFromCell::IsHLODRelevant::__anon05e8b9770302

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceActorsFromCell.cpp, строка 208 · function

```
UWorldPartitionHLODSourceActorsFromCell::IsHLODRelevant::__anon05e8b9770302(const FWorldPartitionRuntimeCellObjectMapping& Actor)
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — [&ActorInstanceGuid]
209 Возвращает Actor.ActorInstanceGuid == ActorInstanceGuid
```

<a id="sym-1362389"></a>

## UWorldPartitionHLODSourceActorsFromCell::ComputeHLODHash

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceActorsFromCell.cpp, строка 213 · function

```
void UWorldPartitionHLODSourceActorsFromCell::ComputeHLODHash(FHLODHashBuilder & InHashBuilder) const
```

AST · строки 213–220

```
215 Вызывает Super::ComputeHLODHash(InHashBuilder)
218 Объявляет — uint32 SourceActorsHash = GetSourceActorsHash(Actors);
219 Вызывает InHashBuilder.HashField(SourceActorsHash, TEXT("SourceActorsHash"))
```

<a id="sym-1362390"></a>

## UWorldPartitionHLODSourceActorsFromCell::SetActors

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceActorsFromCell.cpp, строка 222 · function

```
void UWorldPartitionHLODSourceActorsFromCell::SetActors(const TArray<FWorldPartitionRuntimeCellObjectMapping> && InSourceActors)
```

Выполняет присваивание Actors из InSourceActors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 222–225

```
224 Записывает в Actors значение InSourceActors
```

<a id="sym-1362391"></a>

## UWorldPartitionHLODSourceActorsFromCell::GetActors

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceActorsFromCell.cpp, строка 227 · function

```
const TArray<FWorldPartitionRuntimeCellObjectMapping> & UWorldPartitionHLODSourceActorsFromCell::GetActors() const
```

Границы Ctags · строки 227–230

```
229 Возвращает Actors
```

<a id="sym-1362392"></a>

## UWorldPartitionHLODSourceActorsFromLevel::UWorldPartitionHLODSourceActorsFromLevel

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceActorsFromLevel.cpp, строка 16 · function

```
UWorldPartitionHLODSourceActorsFromLevel::UWorldPartitionHLODSourceActorsFromLevel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-1362393"></a>

## UWorldPartitionHLODSourceActorsFromLevel::LoadSourceActors

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceActorsFromLevel.cpp, строка 23 · function

```
bool UWorldPartitionHLODSourceActorsFromLevel::LoadSourceActors(bool & bOutDirty,UWorld * TargetWorld) const
```

AST · строки 23–36

```
25 Объявляет — bool bSuccess = false;
26 Объявляет — ULevelStreamingDynamic* LevelStreaming = ULevelStreamingDynamic::LoadLevelInstanceBySoftObjectPtr(TargetWorld, SourceLevel, FTransform::Identity, bSuccess);
27 Вызывает TargetWorld->FlushLevelStreaming()
29 Объявляет — ULevel* LoadedLevel = LevelStreaming ? LevelStreaming->GetLoadedLevel() : nullptr;
30 Если (LoadedLevel != nullptr)
32   Вызывает ResetLoaders(LoadedLevel->GetPackage())
35 Возвращает bSuccess && LoadedLevel != nullptr
```

<a id="sym-1362394"></a>

## UWorldPartitionHLODSourceActorsFromLevel::ComputeHLODHash

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceActorsFromLevel.cpp, строка 38 · function

```
void UWorldPartitionHLODSourceActorsFromLevel::ComputeHLODHash(FHLODHashBuilder & InHashBuilder) const
```

AST · строки 38–43

```
40 Вызывает Super::ComputeHLODHash(InHashBuilder)
42 Вызывает InHashBuilder.HashField(SourceLevel.GetUniqueID().GetLongPackageName(), GET_MEMBER_NAME_CHECKED(UWorldPartitionHLODSourceActorsFromLevel, SourceLevel))
```

<a id="sym-1362395"></a>

## UWorldPartitionHLODSourceActorsFromLevel::IsHLODRelevant

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceActorsFromLevel.cpp, строка 45 · function

```
bool UWorldPartitionHLODSourceActorsFromLevel::IsHLODRelevant(AActor * InActor) const
```

AST · строки 45–49

```
47 Вызывает check(InActor)
48 Возвращает InActor->IsHLODRelevant()
```

<a id="sym-1362396"></a>

## UWorldPartitionHLODSourceActorsFromLevel::SetSourceLevel

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceActorsFromLevel.cpp, строка 51 · function

```
void UWorldPartitionHLODSourceActorsFromLevel::SetSourceLevel(const UWorld * InSourceLevel)
```

AST · строки 51–54

```
53 Записывает в SourceLevel значение const_cast<UWorld*>(InSourceLevel)
```

<a id="sym-1362397"></a>

## UWorldPartitionHLODSourceActorsFromLevel::GetSourceLevel

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceActorsFromLevel.cpp, строка 56 · function

```
const TSoftObjectPtr<UWorld> & UWorldPartitionHLODSourceActorsFromLevel::GetSourceLevel() const
```

Границы Ctags · строки 56–59

```
58 Возвращает SourceLevel
```

<a id="sym-1362398"></a>

## AWorldPartitionHLODSourceCellPlaceholder::AWorldPartitionHLODSourceCellPlaceholder

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceCellPlaceholderActor.cpp, строка 11 · function

```
AWorldPartitionHLODSourceCellPlaceholder::AWorldPartitionHLODSourceCellPlaceholder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–18

```
12 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITOR , HLODActorDescInstance(nullptr)
17 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("Root"))
```

<a id="sym-1362399"></a>

## AWorldPartitionHLODSourceCellPlaceholder::InitFrom

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceCellPlaceholderActor.cpp, строка 21 · function

```
void AWorldPartitionHLODSourceCellPlaceholder::InitFrom(const FWorldPartitionActorDescInstance * InHLODActorDescInstance)
```

AST · строки 21–30

```
23 Записывает в HLODActorDescInstance значение InHLODActorDescInstance
24 Записывает в HLODActorGuid значение HLODActorDescInstance->GetContainerInstance()->GetContainerID().GetActorGuid(HLODActorDescInstance->GetGuid())
26 Вызывает SetActorTransform(HLODActorDescInstance->GetActorTransform())
27 Вызывает SetRuntimeGrid(HLODActorDescInstance->GetRuntimeGrid())
28 Вызывает SetIsSpatiallyLoaded(HLODActorDescInstance->GetActorDesc()->GetIsSpatiallyLoadedRaw())
29 Записывает в bIsEditorOnlyActor значение HLODActorDescInstance->GetActorIsEditorOnly()
```

<a id="sym-1362400"></a>

## AWorldPartitionHLODSourceCellPlaceholder::GetHLODActorGuid

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceCellPlaceholderActor.cpp, строка 32 · function

```
const FGuid & AWorldPartitionHLODSourceCellPlaceholder::GetHLODActorGuid() const
```

Границы Ctags · строки 32–35

```
34 Возвращает HLODActorGuid
```

<a id="sym-1362401"></a>

## AWorldPartitionHLODSourceCellPlaceholder::SetPlaceholderType

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceCellPlaceholderActor.cpp, строка 37 · function

```
void AWorldPartitionHLODSourceCellPlaceholder::SetPlaceholderType(EHLODSourceCellPlaceholderType InPlaceholderType)
```

Выполняет присваивание PlaceholderType из InPlaceholderType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в PlaceholderType значение InPlaceholderType
```

<a id="sym-1362402"></a>

## AWorldPartitionHLODSourceCellPlaceholder::GetPlaceholderType

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceCellPlaceholderActor.cpp, строка 42 · function

```
EHLODSourceCellPlaceholderType AWorldPartitionHLODSourceCellPlaceholder::GetPlaceholderType() const
```

AST · строки 42–45

```
44 Возвращает PlaceholderType
```

<a id="sym-1362403"></a>

## AWorldPartitionHLODSourceCellPlaceholder::GetStreamingBounds

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceCellPlaceholderActor.cpp, строка 47 · function

```
void AWorldPartitionHLODSourceCellPlaceholder::GetStreamingBounds(FBox & OutRuntimeBounds,FBox & OutEditorBounds) const
```

AST · строки 47–68

```
49 Если (HLODActorDescInstance)
51   Если (PlaceholderType == EHLODSourceCellPlaceholderType::StandaloneHLOD)
54     Записывает в OutRuntimeBounds значение HLODActorDescInstance->GetRuntimeBounds()
55     Записывает в OutEditorBounds значение HLODActorDescInstance->GetEditorBounds()
57   Иначе
60     Записывает в OutRuntimeBounds значение HLODActorDescInstance->GetActorDesc()->GetRuntimeBounds()
61     Записывает в OutEditorBounds значение HLODActorDescInstance->GetActorDesc()->GetEditorBounds()
64 Иначе
66   Записывает в OutRuntimeBounds значение OutEditorBounds = FBox(EForceInit::ForceInit)
```

<a id="sym-1362404"></a>

## AWorldPartitionHLODSourceCellPlaceholder::CreateClassActorDesc

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceCellPlaceholderActor.cpp, строка 70 · function

```
TUniquePtr<FWorldPartitionActorDesc> AWorldPartitionHLODSourceCellPlaceholder::CreateClassActorDesc() const
```

AST · строки 70–73

```
72 Возвращает TUniquePtr<FWorldPartitionActorDesc>(new FHLODSourceCellPlaceholderActorDesc())
```

<a id="sym-1362405"></a>

## FHLODSourceCellPlaceholderActorDesc::Init

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceCellPlaceholderActorDesc.cpp, строка 8 · function

```
void FHLODSourceCellPlaceholderActorDesc::Init(const AActor * InActor)
```

AST · строки 8–18

```
10 Вызывает FWorldPartitionActorDesc::Init(InActor)
12 Если (!bIsDefaultActorDesc)
14   Объявляет — const AWorldPartitionHLODSourceCellPlaceholder* PlaceholderActor = CastChecked<AWorldPartitionHLODSourceCellPlaceholder>(InActor);
15   Записывает в HLODActorGuid значение PlaceholderActor->GetHLODActorGuid()
16   Записывает в PlaceholderType значение PlaceholderActor->GetPlaceholderType()
```

<a id="sym-1362406"></a>

## FHLODSourceCellPlaceholderActorDesc::Equals

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceCellPlaceholderActorDesc.cpp, строка 20 · function

```
bool FHLODSourceCellPlaceholderActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

AST · строки 20–29

```
22 Если (FWorldPartitionActorDesc::Equals(Other))
24   Объявляет — const FHLODSourceCellPlaceholderActorDesc* OtherDesc = static_cast<const FHLODSourceCellPlaceholderActorDesc*>(Other);
25   Возвращает HLODActorGuid == OtherDesc->HLODActorGuid && PlaceholderType == OtherDesc->PlaceholderType
28 Возвращает false
```

<a id="sym-1362407"></a>

## FHLODSourceCellPlaceholderActorDesc::GetHLODActorGuid

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceCellPlaceholderActorDesc.cpp, строка 31 · function

```
const FGuid & FHLODSourceCellPlaceholderActorDesc::GetHLODActorGuid() const
```

Границы Ctags · строки 31–34

```
33 Возвращает HLODActorGuid
```

<a id="sym-1362408"></a>

## FHLODSourceCellPlaceholderActorDesc::GetPlaceholderType

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceCellPlaceholderActorDesc.cpp, строка 36 · function

```
EHLODSourceCellPlaceholderType FHLODSourceCellPlaceholderActorDesc::GetPlaceholderType() const
```

AST · строки 36–39

```
38 Возвращает PlaceholderType
```

<a id="sym-1362409"></a>

## FHLODSourceCellPlaceholderActorDesc::GetSizeOf

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceCellPlaceholderActorDesc.cpp, строка 41 · function

```
uint32 FHLODSourceCellPlaceholderActorDesc::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FHLODSourceCellPlaceholderActorDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает sizeof(FHLODSourceCellPlaceholderActorDesc)
```

<a id="sym-1362410"></a>

## FHLODSourceCellPlaceholderActorDesc::Serialize

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODSourceCellPlaceholderActorDesc.cpp, строка 46 · function

```
void FHLODSourceCellPlaceholderActorDesc::Serialize(FArchive & Ar)
```

AST · строки 46–49

```
48 Вызывает ensureMsgf(false, TEXT("FHLODSourceCellPlaceholderActorDesc is not expected to be serialized"))
```

<a id="sym-1362411"></a>

## UE::Private::HLOD::RemoveCollisionData

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODUtils.cpp, строка 11 · function

```
void UE::Private::HLOD::RemoveCollisionData(UStaticMesh * InStaticMesh)
```

AST · строки 11–23

```
13 Если (UBodySetup* BodySetup = InStaticMesh->GetBodySetup())
16   Объявляет — FGuid PreviousBodySetupGuid = BodySetup->BodySetupGuid;
17   Вызывает BodySetup->DefaultInstance.SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
18   Записывает в BodySetup->bNeverNeedsCookedCollisionData значение true
19   Записывает в BodySetup->bHasCookedCollisionData значение false
20   Вызывает BodySetup->InvalidatePhysicsData()
21   Записывает в BodySetup->BodySetupGuid значение PreviousBodySetupGuid
```

<a id="sym-1362412"></a>

## UE::Private::HLOD::RemoveCollisionData

Source/Runtime/Engine/Private/WorldPartition/HLOD/HLODUtils.h, строка 9 · prototype

```
void UE::Private::HLOD::RemoveCollisionData(UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362411)

<a id="sym-1362413"></a>

## UMaterialParameterCollectionHLODModifier::UMaterialParameterCollectionHLODModifier

Source/Runtime/Engine/Private/WorldPartition/HLOD/MaterialParameterCollectionHLODModifier.cpp, строка 10 · function

```
UMaterialParameterCollectionHLODModifier::UMaterialParameterCollectionHLODModifier(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-1362414"></a>

## UMaterialParameterCollectionHLODModifier::CanModifyHLOD

Source/Runtime/Engine/Private/WorldPartition/HLOD/MaterialParameterCollectionHLODModifier.cpp, строка 17 · function

```
bool UMaterialParameterCollectionHLODModifier::CanModifyHLOD(TSubclassOf<UHLODBuilder> InHLODBuilderClass) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–20

```
19 Возвращает true
```

<a id="sym-1362415"></a>

## UMaterialParameterCollectionHLODModifier::BeginHLODBuild

Source/Runtime/Engine/Private/WorldPartition/HLOD/MaterialParameterCollectionHLODModifier.cpp, строка 22 · function

```
void UMaterialParameterCollectionHLODModifier::BeginHLODBuild(const FHLODBuildContext & InHLODBuildContext)
```

AST · строки 22–33

```
25 Записывает в HLODBuildContext значение &InHLODBuildContext
26 Если (MPC != nullptr)
28   Если (UMaterialParameterCollectionInstance* Instance = HLODBuildContext->BuildWorld->GetParameterCollectionInstance(MPC))
30     Вызывает ApplyScalarParameterOverrides(Instance)
```

<a id="sym-1362416"></a>

## UMaterialParameterCollectionHLODModifier::EndHLODBuild

Source/Runtime/Engine/Private/WorldPartition/HLOD/MaterialParameterCollectionHLODModifier.cpp, строка 35 · function

```
void UMaterialParameterCollectionHLODModifier::EndHLODBuild(TArray<UActorComponent * > & InOutComponents)
```

AST · строки 35–44

```
37 Если (MPC != nullptr)
39   Если (UMaterialParameterCollectionInstance* Instance = HLODBuildContext->BuildWorld->GetParameterCollectionInstance(MPC))
41     Вызывает RestoreScalarParameterValues(Instance)
```

<a id="sym-1362417"></a>

## UMaterialParameterCollectionHLODModifier::ApplyScalarParameterOverrides

Source/Runtime/Engine/Private/WorldPartition/HLOD/MaterialParameterCollectionHLODModifier.cpp, строка 46 · function

```
void UMaterialParameterCollectionHLODModifier::ApplyScalarParameterOverrides(UMaterialParameterCollectionInstance * Instance)
```

AST · строки 46–56

```
48 Цикл — for (int32 ParameterIndex = 0; ParameterIndex < ScalarParameters.Num(); ParameterIndex++)
50   Объявляет — const FHLODModifierScalarParameter& Parameter = ScalarParameters[ParameterIndex];
51   Объявляет — float CurScalarVal;
52   Вызывает Instance->GetScalarParameterValue(Parameter.ParameterName, CurScalarVal)
53   Вызывает Instance->SetScalarParameterValue(Parameter.ParameterName, Parameter.OverrideValue)
54   Вызывает CachedScalarParameterValues.Add(CurScalarVal)
```

<a id="sym-1362418"></a>

## UMaterialParameterCollectionHLODModifier::RestoreScalarParameterValues

Source/Runtime/Engine/Private/WorldPartition/HLOD/MaterialParameterCollectionHLODModifier.cpp, строка 58 · function

```
void UMaterialParameterCollectionHLODModifier::RestoreScalarParameterValues(UMaterialParameterCollectionInstance * Instance)
```

AST · строки 58–66

```
61 Цикл — for (int32 ParameterIndex = ScalarParameters.Num() - 1; ParameterIndex >= 0; ParameterIndex--)
63   Объявляет — const FHLODModifierScalarParameter& Parameter = ScalarParameters[ParameterIndex];
64   Вызывает Instance->SetScalarParameterValue(Parameter.ParameterName, CachedScalarParameterValues[ParameterIndex])
```

<a id="sym-1362419"></a>

## AWorldPartitionStandaloneHLOD::AWorldPartitionStandaloneHLOD

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODActor.cpp, строка 11 · function

```
AWorldPartitionStandaloneHLOD::AWorldPartitionStandaloneHLOD(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–22

```
12 Инициализирует — : Super(ObjectInitializer) , LevelInstanceActorGuid(this) , LevelInstanceActorImpl(this)
16 Записывает в RootComponent значение CreateDefaultSubobject<ULevelInstanceComponent>(TEXT("Root"))
17 Записывает в RootComponent->Mobility значение EComponentMobility::Static
19 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20   Записывает в bDefaultOutlinerExpansionState значение false
```

<a id="sym-1362420"></a>

## AWorldPartitionStandaloneHLOD::GetLevelInstanceID

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODActor.cpp, строка 24 · function

```
const FLevelInstanceID & AWorldPartitionStandaloneHLOD::GetLevelInstanceID() const
```

Возвращает результат LevelInstanceActorImpl.GetLevelInstanceID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 24–27

```
26 Возвращает LevelInstanceActorImpl.GetLevelInstanceID()
```

<a id="sym-1362421"></a>

## AWorldPartitionStandaloneHLOD::HasValidLevelInstanceID

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODActor.cpp, строка 29 · function

```
bool AWorldPartitionStandaloneHLOD::HasValidLevelInstanceID() const
```

Возвращает результат LevelInstanceActorImpl.HasValidLevelInstanceID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LevelInstanceActorImpl.HasValidLevelInstanceID()
```

<a id="sym-1362422"></a>

## AWorldPartitionStandaloneHLOD::GetLevelInstanceGuid

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODActor.cpp, строка 34 · function

```
const FGuid & AWorldPartitionStandaloneHLOD::GetLevelInstanceGuid() const
```

Возвращает результат LevelInstanceActorGuid.GetGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 34–37

```
36 Возвращает LevelInstanceActorGuid.GetGuid()
```

<a id="sym-1362423"></a>

## AWorldPartitionStandaloneHLOD::GetWorldAsset

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODActor.cpp, строка 39 · function

```
const TSoftObjectPtr<UWorld> & AWorldPartitionStandaloneHLOD::GetWorldAsset() const
```

Границы Ctags · строки 39–42

```
41 Возвращает WorldAsset
```

<a id="sym-1362424"></a>

## AWorldPartitionStandaloneHLOD::IsLoadingEnabled

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODActor.cpp, строка 44 · function

```
bool AWorldPartitionStandaloneHLOD::IsLoadingEnabled() const
```

Возвращает результат LevelInstanceActorImpl.IsLoadingEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает LevelInstanceActorImpl.IsLoadingEnabled()
```

<a id="sym-1362425"></a>

## AWorldPartitionStandaloneHLOD::SetWorldAsset

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODActor.cpp, строка 49 · function

```
bool AWorldPartitionStandaloneHLOD::SetWorldAsset(TSoftObjectPtr<UWorld> InWorldAsset)
```

AST · строки 49–53

```
51 Записывает в WorldAsset значение InWorldAsset
52 Возвращает true
```

<a id="sym-1362426"></a>

## AWorldPartitionStandaloneHLOD::GetLevelInstanceComponent

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODActor.cpp, строка 56 · function

```
ULevelInstanceComponent * AWorldPartitionStandaloneHLOD::GetLevelInstanceComponent() const
```

AST · строки 56–59

```
58 Возвращает Cast<ULevelInstanceComponent>(RootComponent)
```

<a id="sym-1362427"></a>

## AWorldPartitionStandaloneHLOD::GetDesiredRuntimeBehavior

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODActor.cpp, строка 61 · function

```
ELevelInstanceRuntimeBehavior AWorldPartitionStandaloneHLOD::GetDesiredRuntimeBehavior() const
```

AST · строки 61–64

```
63 Возвращает ELevelInstanceRuntimeBehavior::Partitioned
```

<a id="sym-1362428"></a>

## AWorldPartitionStandaloneHLOD::GetDefaultRuntimeBehavior

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODActor.cpp, строка 66 · function

```
ELevelInstanceRuntimeBehavior AWorldPartitionStandaloneHLOD::GetDefaultRuntimeBehavior() const
```

AST · строки 66–69

```
68 Возвращает ELevelInstanceRuntimeBehavior::Partitioned
```

<a id="sym-1362429"></a>

## AWorldPartitionStandaloneHLOD::CanEditChange

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODActor.cpp, строка 71 · function

```
bool AWorldPartitionStandaloneHLOD::CanEditChange(const FProperty * InProperty) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–74

```
73 Возвращает false
```

<a id="sym-1362430"></a>

## AWorldPartitionStandaloneHLOD::CanEditChangeComponent

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODActor.cpp, строка 76 · function

```
bool AWorldPartitionStandaloneHLOD::CanEditChangeComponent(const UActorComponent * Component,const FProperty * InProperty) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–79

```
78 Возвращает false
```

<a id="sym-1362431"></a>

## AWorldPartitionStandaloneHLOD::PostRegisterAllComponents

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODActor.cpp, строка 82 · function

```
void AWorldPartitionStandaloneHLOD::PostRegisterAllComponents()
```

AST · строки 82–99

```
84 Вызывает Super::PostRegisterAllComponents()
86 Если (GetLocalRole() == ENetRole::ROLE_Authority && GetWorld()->IsGameWorld())
88   Ветка препроцессора — #if !WITH_EDITOR
90     Вызывает LevelInstanceActorGuid.AssignIfInvalid()
92   Записывает в LevelInstanceSpawnGuid значение LevelInstanceActorGuid.GetGuid()
95 Если (LevelInstanceActorGuid.IsValid())
97   Вызывает LevelInstanceActorImpl.RegisterLevelInstance()
```

<a id="sym-1362432"></a>

## AWorldPartitionStandaloneHLOD::PostUnregisterAllComponents

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODActor.cpp, строка 101 · function

```
void AWorldPartitionStandaloneHLOD::PostUnregisterAllComponents()
```

AST · строки 101–106

```
103 Вызывает Super::PostUnregisterAllComponents()
105 Вызывает LevelInstanceActorImpl.UnregisterLevelInstance()
```

<a id="sym-1362433"></a>

## AWorldPartitionStandaloneHLOD::CreateClassActorDesc

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODActor.cpp, строка 109 · function

```
TUniquePtr<FWorldPartitionActorDesc> AWorldPartitionStandaloneHLOD::CreateClassActorDesc() const
```

AST · строки 109–112

```
111 Возвращает TUniquePtr<FWorldPartitionActorDesc>(new FLevelInstanceActorDesc())
```

<a id="sym-1362434"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogStandaloneHLODSubsystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1362435"></a>

## UWorldPartitionStandaloneHLODSubsystem::Initialize

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 21 · function

```
void UWorldPartitionStandaloneHLODSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 21–37

```
23 Записывает в bRefreshCachedHLODSetups значение true
25 Вызывает Collection.InitializeDependency<UWorldPartitionSubsystem>()
27 Вызывает Super::Initialize(Collection)
29 Вызывает GetWorld()->OnWorldPartitionInitialized().AddUObject(this, &UWorldPartitionStandaloneHLODSubsystem::OnWorldPartitionInitialized)
30 Вызывает GetWorld()->OnWorldPartitionUninitialized().AddUObject(this, &UWorldPartitionStandaloneHLODSubsystem::OnWorldPartitionUninitialized)
32 Вызывает GEngine->OnLevelActorAdded().AddUObject(this, &UWorldPartitionStandaloneHLODSubsystem::OnActorChanged)
33 Вызывает GEngine->OnActorMoved().AddUObject(this, &UWorldPartitionStandaloneHLODSubsystem::OnActorChanged)
34 Вызывает GEngine->OnLevelActorDeleted().AddUObject(this, &UWorldPartitionStandaloneHLODSubsystem::OnActorDeleted)
35 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddUObject(this, &UWorldPartitionStandaloneHLODSubsystem::OnObjectPropertyChanged)
36 Вызывает FWorldDelegates::LevelAddedToWorld.AddUObject(this, &UWorldPartitionStandaloneHLODSubsystem::OnLevelAddedToWorld)
```

<a id="sym-1362436"></a>

## UWorldPartitionStandaloneHLODSubsystem::Deinitialize

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 39 · function

```
void UWorldPartitionStandaloneHLODSubsystem::Deinitialize()
```

AST · строки 39–50

```
41 Вызывает Super::Deinitialize()
43 Вызывает GetWorld()->OnWorldPartitionInitialized().RemoveAll(this)
44 Вызывает GetWorld()->OnWorldPartitionUninitialized().RemoveAll(this)
46 Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
47 Вызывает GEngine->OnActorMoved().RemoveAll(this)
48 Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
49 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-1362437"></a>

## UWorldPartitionStandaloneHLODSubsystem::DoesSupportWorldType

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 52 · function

```
bool UWorldPartitionStandaloneHLODSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

AST · строки 52–55

```
54 Возвращает WorldType == EWorldType::Editor || WorldType == EWorldType::Inactive
```

<a id="sym-1362438"></a>

## UWorldPartitionStandaloneHLODSubsystem::ShouldCreateSubsystem

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 57 · function

```
bool UWorldPartitionStandaloneHLODSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 57–60

```
59 Возвращает Super::ShouldCreateSubsystem(Outer) && GetDefault<UEditorExperimentalSettings>()->bEnableStandaloneHLOD
```

<a id="sym-1362439"></a>

## UWorldPartitionStandaloneHLODSubsystem::OnWorldPartitionInitialized

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 62 · function

```
void UWorldPartitionStandaloneHLODSubsystem::OnWorldPartitionInitialized(UWorldPartition * InWorldPartition)
```

AST · строки 62–84

```
64 Вызывает InWorldPartition->OnActorDescContainerInstanceRegistered.AddUObject(this, &UWorldPartitionStandaloneHLODSubsystem::OnActorDescContainerInstanceRegistered)
65 Вызывает InWorldPartition->OnActorDescContainerInstanceUnregistered.AddUObject(this, &UWorldPartitionStandaloneHLODSubsystem::OnActorDescContainerInstanceUnregistered)
68 Вызывает InWorldPartition->ForEachActorDescContainerInstance([this](UActorDescContainerInstance* InContainerInstance) { OnActorDescContainerInstanceRegistered(InContainerInstance); })
73 Если (InWorldPartition->HasStandaloneHLOD())
75   Объявляет — FStandaloneHLODActorParams Params;
77   Записывает в Params.Guid значение FGuid()
78   Записывает в Params.Transform значение FTransform::Identity
79   Записывает в Params.WorldPackageName значение InWorldPartition->GetPackage()->GetPathName()
80   Записывает в Params.ActorLabel значение InWorldPartition->GetWorld()->GetName()
82   Вызывает UpdateStandaloneHLODActors(Params)
```

<a id="sym-1362440"></a>

## UWorldPartitionStandaloneHLODSubsystem::OnWorldPartitionInitialized::__anon02c441de0102

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 69 · function

```
UWorldPartitionStandaloneHLODSubsystem::OnWorldPartitionInitialized::__anon02c441de0102(UActorDescContainerInstance* InContainerInstance)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [this]
70 Вызывает OnActorDescContainerInstanceRegistered(InContainerInstance)
```

<a id="sym-1362441"></a>

## UWorldPartitionStandaloneHLODSubsystem::OnWorldPartitionUninitialized

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 86 · function

```
void UWorldPartitionStandaloneHLODSubsystem::OnWorldPartitionUninitialized(UWorldPartition * InWorldPartition)
```

AST · строки 86–90

```
88 Вызывает InWorldPartition->OnActorDescContainerInstanceRegistered.RemoveAll(this)
89 Вызывает InWorldPartition->OnActorDescContainerInstanceUnregistered.RemoveAll(this)
```

<a id="sym-1362442"></a>

## UWorldPartitionStandaloneHLODSubsystem::OnActorChanged

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 92 · function

```
void UWorldPartitionStandaloneHLODSubsystem::OnActorChanged(AActor * InActor)
```

AST · строки 92–129

```
94 Если (ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(InActor))
97   Если (LevelInstance->GetDesiredRuntimeBehavior() == ELevelInstanceRuntimeBehavior::LevelStreaming)
99     Объявляет — FStandaloneHLODActorParams Params;
101     Записывает в Params.Guid значение InActor->GetActorGuid()
102     Записывает в Params.Transform значение InActor->GetActorTransform()
103     Записывает в Params.WorldPackageName значение LevelInstance->GetWorldAssetPackage()
104     Записывает в Params.ActorLabel значение InActor->GetActorLabel()
106     Вызывает UpdateStandaloneHLODActors(Params)
110   Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = GetWorld()->GetSubsystem<ULevelInstanceSubsystem>();
111   Вызывает LevelInstanceSubsystem->ForEachLevelInstanceChild(LevelInstance, /*bRecursive=*/false, [this](ILevelInstanceInterface* ChildLevelInstance) { OnActorChanged(CastChecked<AActor>(ChildLevelInstance)); return true; })
118   Если (UWorldPartition* WorldPartition = GetWorld()->GetWorldPartition())
120     Если (FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstance(InActor->GetActorGuid()))
122       Если (FLevelInstanceActorDesc* LevelInstanceActorDesc = (FLevelInstanceActorDesc*)ActorDescInstance->GetActorDesc())
124         Вызывает UpdateStandaloneHLODActorsRecursive(*LevelInstanceActorDesc, InActor->GetActorTransform(), /*bChildrenOnly=*/true)
```

<a id="sym-1362443"></a>

## UWorldPartitionStandaloneHLODSubsystem::OnActorChanged::__anon02c441de0202

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 112 · function

```
UWorldPartitionStandaloneHLODSubsystem::OnActorChanged::__anon02c441de0202(ILevelInstanceInterface* ChildLevelInstance)
```

Лямбда AST · строки 112–115

```
111 Захват лямбды — [this]
113 Вызывает OnActorChanged(CastChecked<AActor>(ChildLevelInstance))
114 Возвращает true
```

<a id="sym-1362444"></a>

## UWorldPartitionStandaloneHLODSubsystem::OnActorDeleted

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 131 · function

```
void UWorldPartitionStandaloneHLODSubsystem::OnActorDeleted(AActor * InActor)
```

AST · строки 131–158

```
133 Если (ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(InActor))
136   Вызывает DeleteStandaloneHLODActors(InActor->GetActorGuid())
139   Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = GetWorld()->GetSubsystem<ULevelInstanceSubsystem>();
140   Вызывает LevelInstanceSubsystem->ForEachLevelInstanceChild(LevelInstance, /*bRecursive=*/false, [this](ILevelInstanceInterface* ChildLevelInstance) { OnActorDeleted(CastChecked<AActor>(ChildLevelInstance)); return true; })
147   Если (UWorldPartition* WorldPartition = GetWorld()->GetWorldPartition())
149     Если (FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstance(InActor->GetActorGuid()))
151       Если (FLevelInstanceActorDesc* LevelInstanceActorDesc = (FLevelInstanceActorDesc*)ActorDescInstance->GetActorDesc())
153         Вызывает DeleteStandaloneHLODActorsRecursive(*LevelInstanceActorDesc)
```

<a id="sym-1362445"></a>

## UWorldPartitionStandaloneHLODSubsystem::OnActorDeleted::__anon02c441de0302

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 141 · function

```
UWorldPartitionStandaloneHLODSubsystem::OnActorDeleted::__anon02c441de0302(ILevelInstanceInterface* ChildLevelInstance)
```

Лямбда AST · строки 141–144

```
140 Захват лямбды — [this]
142 Вызывает OnActorDeleted(CastChecked<AActor>(ChildLevelInstance))
143 Возвращает true
```

<a id="sym-1362446"></a>

## UWorldPartitionStandaloneHLODSubsystem::OnObjectPropertyChanged

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 160 · function

```
void UWorldPartitionStandaloneHLODSubsystem::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 160–175

```
162 Если (const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(InObject))
164   Если (AWorldPartitionStandaloneHLOD* StandaloneHLOD = Cast<AWorldPartitionStandaloneHLOD>(InObject))
166     Завершает вызов без значения
169   Если (AActor* Actor = Cast<AActor>(InObject))
171     Вызывает OnActorDeleted(Actor)
172     Вызывает OnActorChanged(Actor)
```

<a id="sym-1362447"></a>

## UWorldPartitionStandaloneHLODSubsystem::OnActorDescContainerInstanceRegistered

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 177 · function

```
void UWorldPartitionStandaloneHLODSubsystem::OnActorDescContainerInstanceRegistered(UActorDescContainerInstance * InContainerInstance)
```

AST · строки 177–195

```
179 Цикл — for (UActorDescContainerInstance::TConstIterator<> Iterator(InContainerInstance); Iterator; ++Iterator)
181   Если (Iterator->GetActorDesc()->HasStandaloneHLOD())
183     Объявляет — const FLevelInstanceActorDesc& LevelInstanceActorDesc = *(FLevelInstanceActorDesc*)Iterator->GetActorDesc();
184     Объявляет — FTransform ContainerTransform = FTransform::Identity;
185     Если (const UActorDescContainerInstance* ParentContainerInstance = InContainerInstance->GetParentContainerInstance())
187       Если (FWorldPartitionActorDescInstance* ParentContainerActorDescInstance = ParentContainerInstance->GetActorDescInstance(InContainerInstance->GetContainerActorGuid()))
189         Записывает в ContainerTransform значение ContainerTransform * ParentContainerActorDescInstance->GetActorTransform()
192     Вызывает UpdateStandaloneHLODActorsRecursive(LevelInstanceActorDesc, ContainerTransform * LevelInstanceActorDesc.GetActorTransform(), /*bChildrenOnly=*/false)
```

<a id="sym-1362448"></a>

## UWorldPartitionStandaloneHLODSubsystem::OnActorDescContainerInstanceUnregistered

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 197 · function

```
void UWorldPartitionStandaloneHLODSubsystem::OnActorDescContainerInstanceUnregistered(UActorDescContainerInstance * InContainerInstance)
```

AST · строки 197–209

```
199 Цикл — for (UActorDescContainerInstance::TConstIterator<> Iterator(InContainerInstance); Iterator; ++Iterator)
201   Если (Iterator->GetActorDesc()->HasStandaloneHLOD())
203     Если (FLevelInstanceActorDesc* LevelInstanceActorDesc = (FLevelInstanceActorDesc*)Iterator->GetActorDesc())
205       Вызывает DeleteStandaloneHLODActorsRecursive(*LevelInstanceActorDesc)
```

<a id="sym-1362449"></a>

## UWorldPartitionStandaloneHLODSubsystem::OnLevelAddedToWorld

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 211 · function

```
void UWorldPartitionStandaloneHLODSubsystem::OnLevelAddedToWorld(ULevel * Level,UWorld * World)
```

AST · строки 211–222

```
213 Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = GetWorld()->GetSubsystem<ULevelInstanceSubsystem>();
214 Если (ILevelInstanceInterface* LevelInstance = LevelInstanceSubsystem ? LevelInstanceSubsystem->GetOwningLevelInstance(Level) : nullptr)
216   Вызывает LevelInstanceSubsystem->ForEachLevelInstanceChild(LevelInstance, /*bRecursive=*/false, [this](ILevelInstanceInterface* ChildLevelInstance) { OnActorChanged(CastChecked<AActor>(ChildLevelInstance)); return true; })
```

<a id="sym-1362450"></a>

## UWorldPartitionStandaloneHLODSubsystem::OnLevelAddedToWorld::__anon02c441de0402

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 217 · function

```
UWorldPartitionStandaloneHLODSubsystem::OnLevelAddedToWorld::__anon02c441de0402(ILevelInstanceInterface* ChildLevelInstance)
```

Лямбда AST · строки 217–220

```
216 Захват лямбды — [this]
218 Вызывает OnActorChanged(CastChecked<AActor>(ChildLevelInstance))
219 Возвращает true
```

<a id="sym-1362451"></a>

## UWorldPartitionStandaloneHLODSubsystem::UpdateStandaloneHLODActorsRecursive

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 224 · function

```
void UWorldPartitionStandaloneHLODSubsystem::UpdateStandaloneHLODActorsRecursive(const FLevelInstanceActorDesc & InLevelInstanceActorDesc,const FTransform InActorTransform,bool bChildrenOnly)
```

AST · строки 224–248

```
226 Если (!bChildrenOnly && InLevelInstanceActorDesc.GetDesiredRuntimeBehavior() == ELevelInstanceRuntimeBehavior::LevelStreaming)
228   Объявляет — FStandaloneHLODActorParams Params;
229   Записывает в Params.Guid значение InLevelInstanceActorDesc.GetGuid()
230   Записывает в Params.Transform значение InActorTransform
231   Записывает в Params.WorldPackageName значение InLevelInstanceActorDesc.GetChildContainerPackage().ToString()
232   Записывает в Params.ActorLabel значение InLevelInstanceActorDesc.GetActorLabel().ToString()
234   Вызывает UpdateStandaloneHLODActors(Params)
237 Объявляет — UActorDescContainer* Container = UActorDescContainerSubsystem::GetChecked().RegisterContainer({InLevelInstanceActorDesc.GetChildContainerPackage()});
238 Цикл — for (FActorDescList::TConstIterator<> ActorDescIt(Container); ActorDescIt; ++ActorDescIt)
240   Если (ActorDescIt->HasStandaloneHLOD())
242     Объявляет — const FLevelInstanceActorDesc& LevelInstanceActorDesc = *static_cast<const FLevelInstanceActorDesc*>(*ActorDescIt);
244     Вызывает UpdateStandaloneHLODActorsRecursive(LevelInstanceActorDesc, InActorTransform * LevelInstanceActorDesc.GetActorTransform(), /*bChildrenOnly=*/false)
247 Вызывает UActorDescContainerSubsystem::GetChecked().UnregisterContainer(Container)
```

<a id="sym-1362452"></a>

## UWorldPartitionStandaloneHLODSubsystem::UpdateStandaloneHLODActors

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 250 · function

```
void UWorldPartitionStandaloneHLODSubsystem::UpdateStandaloneHLODActors(UWorldPartitionStandaloneHLODSubsystem::FStandaloneHLODActorParams InStandaloneHLODActorParams)
```

AST · строки 250–364

```
252 Объявляет — const FString HLODSuffix = TEXT("_HLOD");
254 Объявляет — TArray<AWorldPartitionStandaloneHLOD*>* HLODActorsPtr = StandaloneHLODActors.Find(InStandaloneHLODActorParams.Guid);
255 Если (HLODActorsPtr)
257   Объявляет — TArray<AWorldPartitionStandaloneHLOD*>& HLODActors = *HLODActorsPtr;
259   Перебор — for (AWorldPartitionStandaloneHLOD* HLODActor : HLODActors)
261     Объявляет — int32 Position = HLODActor->GetActorLabel().Find(HLODSuffix, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
262     Вызывает check(Position != INDEX_NONE)
263     Объявляет — FString NameSuffix = HLODActor->GetActorLabel().RightChop(Position);
264     Объявляет — FString NewActorLabel = InStandaloneHLODActorParams.ActorLabel + NameSuffix;
266     Вызывает HLODActor->SetActorTransform(InStandaloneHLODActorParams.Transform)
267     Вызывает HLODActor->SetActorLabel(NewActorLabel)
270 Иначе
272   Объявляет — FString FolderPath, LevelPackagePrefix;
273   Вызывает UWorldPartitionStandaloneHLODSubsystem::GetStandaloneHLODFolderPathAndPackagePrefix(InStandaloneHLODActorParams.WorldPackageName, FolderPath, LevelPackagePrefix)
275   Объявляет — TArray<FString> Packages;
276   Вызывает FPackageName::FindPackagesInDirectory(Packages, FolderPath)
278   Объявляет — TMap<int32, FActorContainerID> HLODIndexToContainer;
280   Перебор — for (const FString& Package : Packages)
282     Если (!Package.Contains(LevelPackagePrefix))
284       Переходит к следующей итерации — continue;
287     Объявляет — FString PackageName = FPackageName::FilenameToLongPackageName(Package);
288     Если (!FEditorFileUtils::IsMapPackageAsset(PackageName))
290       Переходит к следующей итерации — continue;
293     Объявляет — const FSoftObjectPath LODWorldPackagePath(FTopLevelAssetPath(FName(*PackageName), FName(*FPackageName::GetLongPackageAssetName(PackageName))));
295     Объявляет — int32 Position = PackageName.Find(HLODSuffix, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
296     Вызывает check(Position != INDEX_NONE)
297     Объявляет — FString NameSuffix = PackageName.RightChop(Position);
298     Объявляет — FString ActorLabel = InStandaloneHLODActorParams.ActorLabel + NameSuffix;
299     Объявляет — int32 HLODIndex = FCString::Atoi(*NameSuffix.RightChop(HLODSuffix.Len()));
301     Объявляет — FActorSpawnParameters SpawnParams;
302     Записывает в SpawnParams.ObjectFlags значение RF_Transient
303     Записывает в SpawnParams.Name значение FName(ActorLabel)
304     Записывает в SpawnParams.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Requested
306     Объявляет — UWorldPartitionRuntimeHash* WorldHash = GetWorld()->GetWorldPartition() ? GetWorld()->GetWorldPartition()->RuntimeHash.Get() : nullptr;
307     Если (!WorldHash)
309       Вызывает UE_LOGF(LogStandaloneHLODSubsystem, Log, "RuntimeHash not found in World %ls", *GetWorld()->GetName())
310       Завершает вызов без значения
313     Если (bRefreshCachedHLODSetups)
315       Вызывает WorldHash->ForEachHLODLayer([this](FName RuntimePartitionName, FName HLODSetupName, int32 HLODSetupIndex) { FString RuntimeGrid = FString::Printf(TEXT("%s:%s"), *RuntimePartitionName.ToString(), *HLODSetupName.ToString()); TMap<int32, FName>& HLODSetups = CachedHLODSetups.FindOrAdd(RuntimePartitionName); HLODSetups.Add(HLODSetupIndex, FName(RuntimeGrid)); return true; })
322       Записывает в bRefreshCachedHLODSetups значение false
325     Объявляет — FName RuntimeGrid = NAME_None;
326     Если (TMap<int32, FName>* HLODSetups = CachedHLODSetups.Find(WorldHash->GetDefaultGrid()))
328       Если (FName* RuntimeGridPtr = HLODSetups->Find(HLODIndex))
330         Записывает в RuntimeGrid значение *RuntimeGridPtr
334     Если (RuntimeGrid == NAME_None)
336       Вызывает UE_LOGF(LogStandaloneHLODSubsystem, Log, "Couldn't resolve Runtime Grid for %ls, HLODIndex %d", *WorldHash->GetDefaultGrid().ToString(), HLODIndex)
337       Завершает вызов без значения
340     Объявляет — AWorldPartitionStandaloneHLOD* HLODActor = GetWorld()->SpawnActor<AWorldPartitionStandaloneHLOD>(AWorldPartitionStandaloneHLOD::StaticClass(), InStandaloneHLODActorParams.Transform, SpawnParams);
341     Вызывает HLODActor->SetWorldAsset(TSoftObjectPtr<UWorld>(LODWorldPackagePath))
342     Вызывает HLODActor->SetActorLabel(ActorLabel)
343     Вызывает HLODActor->SetFolderPath(TEXT("HLOD"))
344     Вызывает HLODActor->RegisterAllComponents()
346     Вызывает StandaloneHLODActors.FindOrAdd(InStandaloneHLODActorParams.Guid).Add(HLODActor)
348     Вызывает HLODIndexToContainer.Add(HLODIndex, HLODActor->GetLevelInstanceID().GetContainerID())
353   Вызывает HLODIndexToContainer.KeySort(TLess<int32>())
354   Объявляет — const FActorContainerID* ChildContainer = nullptr;
355   Перебор — for (const TPair<int32, FActorContainerID>& Entry : HLODIndexToContainer)
357     Если (ChildContainer)
359       Вызывает HLODContainerToChildHLODActorsContainer.Add(Entry.Value, *ChildContainer)
361     Записывает в ChildContainer значение &Entry.Value
```

<a id="sym-1362453"></a>

## UWorldPartitionStandaloneHLODSubsystem::UpdateStandaloneHLODActors::__anon02c441de0502

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 316 · function

```
UWorldPartitionStandaloneHLODSubsystem::UpdateStandaloneHLODActors::__anon02c441de0502(FName RuntimePartitionName, FName HLODSetupName, int32 HLODSetupIndex)
```

Лямбда AST · строки 316–321

```
315 Захват лямбды — [this]
317 Объявляет — FString RuntimeGrid = FString::Printf(TEXT("%s:%s"), *RuntimePartitionName.ToString(), *HLODSetupName.ToString());
318 Объявляет — TMap<int32, FName>& HLODSetups = CachedHLODSetups.FindOrAdd(RuntimePartitionName);
319 Вызывает HLODSetups.Add(HLODSetupIndex, FName(RuntimeGrid))
320 Возвращает true
```

<a id="sym-1362454"></a>

## UWorldPartitionStandaloneHLODSubsystem::DeleteStandaloneHLODActorsRecursive

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 366 · function

```
void UWorldPartitionStandaloneHLODSubsystem::DeleteStandaloneHLODActorsRecursive(const FLevelInstanceActorDesc & InLevelInstanceActorDesc)
```

AST · строки 366–380

```
368 Вызывает DeleteStandaloneHLODActors(InLevelInstanceActorDesc.GetGuid())
370 Объявляет — UActorDescContainer* Container = UActorDescContainerSubsystem::GetChecked().RegisterContainer({ InLevelInstanceActorDesc.GetChildContainerPackage() });
371 Цикл — for (FActorDescList::TConstIterator<> ActorDescIt(Container); ActorDescIt; ++ActorDescIt)
373   Если (ActorDescIt->HasStandaloneHLOD())
375     Объявляет — const FLevelInstanceActorDesc& LevelInstanceActorDesc = *static_cast<const FLevelInstanceActorDesc*>(*ActorDescIt);
376     Вызывает DeleteStandaloneHLODActorsRecursive(LevelInstanceActorDesc)
379 Вызывает UActorDescContainerSubsystem::GetChecked().UnregisterContainer(Container)
```

<a id="sym-1362455"></a>

## UWorldPartitionStandaloneHLODSubsystem::DeleteStandaloneHLODActors

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 382 · function

```
void UWorldPartitionStandaloneHLODSubsystem::DeleteStandaloneHLODActors(FGuid InGuid)
```

AST · строки 382–394

```
384 Если (TArray<AWorldPartitionStandaloneHLOD*>* HLODActorsPtr = StandaloneHLODActors.Find(InGuid))
386   Объявляет — TArray<AWorldPartitionStandaloneHLOD*>& HLODActors = *HLODActorsPtr;
387   Перебор — for (AWorldPartitionStandaloneHLOD* HLODActor : HLODActors)
389     Вызывает GetWorld()->DestroyActor(HLODActor)
391   Вызывает HLODActors.Empty()
392   Вызывает StandaloneHLODActors.Remove(InGuid)
```

<a id="sym-1362456"></a>

## UWorldPartitionStandaloneHLODSubsystem::ForEachStandaloneHLODActor

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 396 · function

```
void UWorldPartitionStandaloneHLODSubsystem::ForEachStandaloneHLODActor(TFunctionRef<void (AWorldPartitionStandaloneHLOD *)> Func) const
```

AST · строки 396–406

```
398 Перебор — for (const TPair<FGuid, TArray<AWorldPartitionStandaloneHLOD*>>& Pair : StandaloneHLODActors)
400   Объявляет — const TArray<AWorldPartitionStandaloneHLOD*>& HLODActors = Pair.Value;
401   Перебор — for (AWorldPartitionStandaloneHLOD* HLODActor : HLODActors)
403     Вызывает Func(HLODActor)
```

<a id="sym-1362457"></a>

## UWorldPartitionStandaloneHLODSubsystem::ForEachStandaloneHLODActorWithLevelInstanceGuid

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 408 · function

```
void UWorldPartitionStandaloneHLODSubsystem::ForEachStandaloneHLODActorWithLevelInstanceGuid(TFunctionRef<void (AWorldPartitionStandaloneHLOD *,const FGuid & LevelInstanceGuid)> Func) const
```

AST · строки 408–419

```
410 Перебор — for (const TPair<FGuid, TArray<AWorldPartitionStandaloneHLOD*>>& Pair : StandaloneHLODActors)
412   Объявляет — const FGuid& LevelInstanceGuid = Pair.Key;
413   Объявляет — const TArray<AWorldPartitionStandaloneHLOD*>& HLODActors = Pair.Value;
414   Перебор — for (AWorldPartitionStandaloneHLOD* HLODActor : HLODActors)
416     Вызывает Func(HLODActor, LevelInstanceGuid)
```

<a id="sym-1362458"></a>

## UWorldPartitionStandaloneHLODSubsystem::ForEachStandaloneHLODActorFiltered

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 421 · function

```
void UWorldPartitionStandaloneHLODSubsystem::ForEachStandaloneHLODActorFiltered(FGuid InGuid,TFunctionRef<void (AWorldPartitionStandaloneHLOD *)> Func) const
```

AST · строки 421–432

```
423 Объявляет — const TArray<AWorldPartitionStandaloneHLOD*>* HLODActorsPtr = StandaloneHLODActors.Find(InGuid);
424 Если (HLODActorsPtr)
426   Объявляет — const TArray<AWorldPartitionStandaloneHLOD*>& HLODActors = *HLODActorsPtr;
427   Перебор — for (AWorldPartitionStandaloneHLOD* HLODActor : HLODActors)
429     Вызывает Func(HLODActor)
```

<a id="sym-1362459"></a>

## UWorldPartitionStandaloneHLODSubsystem::GetStandaloneHLODFolderPathAndPackagePrefix

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 434 · function

```
bool UWorldPartitionStandaloneHLODSubsystem::GetStandaloneHLODFolderPathAndPackagePrefix(const FString & InWorldPackageName,FString & OutFolderPath,FString & OutPackagePrefix)
```

AST · строки 434–442

```
436 Объявляет — const FString SourceLongPackagePath = FPackageName::GetLongPackagePath(InWorldPackageName);
437 Объявляет — const FString SourceShortPackageName = FPackageName::GetShortName(InWorldPackageName);
438 Записывает в OutFolderPath значение FString::Printf(TEXT("%s/HLOD"), *SourceLongPackagePath)
439 Записывает в OutPackagePrefix значение FString::Printf(TEXT("%s_HLOD"), *SourceShortPackageName)
441 Возвращает true
```

<a id="sym-1362460"></a>

## UWorldPartitionStandaloneHLODSubsystem::GetChildHLODActorsContainer

Source/Runtime/Engine/Private/WorldPartition/HLOD/StandaloneHLODSubsystem.cpp, строка 444 · function

```
bool UWorldPartitionStandaloneHLODSubsystem::GetChildHLODActorsContainer(const FActorContainerID & InContainerID,FActorContainerID & OutChildContainerID) const
```

AST · строки 444–452

```
446 Если (const FActorContainerID* ChildContainerID = HLODContainerToChildHLODActorsContainer.Find(InContainerID))
448   Записывает в OutChildContainerID значение *ChildContainerID
449   Возвращает true
451 Возвращает false
```

<a id="sym-1362461"></a>

## FLandscapeActorDesc::Init

Source/Runtime/Engine/Private/WorldPartition/Landscape/LandscapeActorDesc.cpp, строка 11 · function

```
void FLandscapeActorDesc::Init(const AActor * InActor)
```

AST · строки 11–36

```
13 Вызывает FPartitionActorDesc::Init(InActor)
15 Если (!bIsDefaultActorDesc)
17   Объявляет — const ALandscapeProxy* LandscapeProxy = CastChecked<ALandscapeProxy>(InActor);
18   Вызывает check(LandscapeProxy)
20   Вызывает SetGridIndices(LandscapeProxy->GetSectionBase().X, LandscapeProxy->GetSectionBase().Y, 0)
22   Объявляет — const ALandscape* LandscapeActor = LandscapeProxy->GetLandscapeActor();
23   Если (LandscapeActor)
25     Записывает в LandscapeActorGuid значение LandscapeActor->GetActorGuid()
30   Объявляет — FBox NewRuntimeBounds = RuntimeBounds;
31   Объявляет — FBox NewEditorBounds = EditorBounds;
32   Вызывает InActor->GetStreamingBounds(NewRuntimeBounds, NewEditorBounds)
33   Вызывает SetRuntimeBounds(NewRuntimeBounds)
34   Вызывает SetEditorBounds(NewEditorBounds)
```

<a id="sym-1362462"></a>

## FLandscapeActorDesc::Serialize

Source/Runtime/Engine/Private/WorldPartition/Landscape/LandscapeActorDesc.cpp, строка 38 · function

```
void FLandscapeActorDesc::Serialize(FArchive & Ar)
```

AST · строки 38–57

```
40 Вызывает FPartitionActorDesc::Serialize(Ar)
42 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
43 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
45 Если (!bIsDefaultActorDesc)
47   Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::FLandscapeActorDescFixupGridIndices)
49     Вызывает SetGridIndices(GridIndexX * GridSize, GridIndexY * GridSize, 0)
52   Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) >= FUE5ReleaseStreamObjectVersion::WorldPartitionLandscapeActorDescSerializeLandscapeActorGuid)
54     Операция — Ar << LandscapeActorGuid
```

<a id="sym-1362463"></a>

## FLandscapeActorDesc::Equals

Source/Runtime/Engine/Private/WorldPartition/Landscape/LandscapeActorDesc.cpp, строка 59 · function

```
bool FLandscapeActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

AST · строки 59–68

```
61 Если (FPartitionActorDesc::Equals(Other))
63   Объявляет — const FLandscapeActorDesc* LandscapeActorDesc = (FLandscapeActorDesc*)Other;
64   Возвращает LandscapeActorGuid == LandscapeActorDesc->LandscapeActorGuid
67 Возвращает false
```

<a id="sym-1362464"></a>

## FLandscapeActorDesc::GetSceneOutlinerParent

Source/Runtime/Engine/Private/WorldPartition/Landscape/LandscapeActorDesc.cpp, строка 70 · function

```
const FGuid & FLandscapeActorDesc::GetSceneOutlinerParent() const
```

Границы Ctags · строки 70–80

```
73 Если (LandscapeActorGuid != GetGuid())
75   Возвращает LandscapeActorGuid
78 Объявляет — static FGuid NoParent;
79 Возвращает NoParent
```

<a id="sym-1362465"></a>

## FLevelInstanceActorDesc::FLevelInstanceActorDesc

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 37 · function

```
FLevelInstanceActorDesc::FLevelInstanceActorDesc()
```

AST · строки 37–42

```
38 Инициализирует — : DesiredRuntimeBehavior(ELevelInstanceRuntimeBehavior::Partitioned) , ChildContainer(nullptr) , bIsChildContainerInstance(false) , bHasStandaloneHLOD(false)
42 Пустое тело функции.
```

<a id="sym-1362466"></a>

## FLevelInstanceActorDesc::~FLevelInstanceActorDesc

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 44 · function

```
FLevelInstanceActorDesc::~FLevelInstanceActorDesc()
```

AST · строки 44–51

```
46 Если (!IsEngineExitRequested())
48   Вызывает UnregisterChildContainer()
49   Вызывает check(!ChildContainer.IsValid())
```

<a id="sym-1362467"></a>

## FLevelInstanceActorDesc::Init

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 53 · function

```
void FLevelInstanceActorDesc::Init(const AActor * InActor)
```

AST · строки 53–124

```
55 Вызывает FWorldPartitionActorDesc::Init(InActor)
57 Объявляет — const ILevelInstanceInterface* LevelInstance = CastChecked<ILevelInstanceInterface>(InActor);
58 Записывает в WorldAsset значение LevelInstance->GetWorldAsset().ToSoftObjectPath()
59 Записывает в DesiredRuntimeBehavior значение LevelInstance->GetDesiredRuntimeBehavior()
60 Записывает в Filter значение LevelInstance->GetFilter()
62 Записывает в bIsChildContainerInstance значение IsChildContainerInstanceInternal()
64 Записывает в bHasStandaloneHLOD значение LevelInstance->HasStandaloneHLOD()
66 Если (LevelInstance->SupportsPropertyOverrides())
68   Если (ULevelInstancePropertyOverrideAsset* Asset = LevelInstance->GetPropertyOverrideAsset())
70     Объявляет — FLevelInstancePropertyOverrideDesc* ExistingOverrideDesc = nullptr;
75     Если (UWorldPartition* WorldPartition = FWorldPartitionHelpers::GetWorldPartition(InActor))
77       Если (FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstance(InActor->GetActorGuid()))
79         Если (FLevelInstanceActorDesc* ExistingActorDesc = (FLevelInstanceActorDesc*)ActorDescInstance->GetActorDesc())
81           Записывает в ExistingOverrideDesc значение ExistingActorDesc->GetOverrideDesc()
86     Записывает в PropertyOverrideAsset значение FSoftObjectPath(Asset)
87     Записывает в PropertyOverrideDesc значение MakeShared<FLevelInstancePropertyOverrideDesc>()
88     Вызывает PropertyOverrideDesc->Init(Asset)
91     Если (ExistingOverrideDesc && ExistingOverrideDesc->GetWorldPackage() == PropertyOverrideDesc->GetWorldPackage())
95       Вызывает PropertyOverrideDesc->TransferNonEditedContainers(ExistingOverrideDesc)
103     Если (Asset->GetPropertyOverridesPerContainer().Num() > 0)
105       Объявляет — TArray<FActorContainerPath> AssetPaths;
107       Вызывает Asset->GetPropertyOverridesPerContainer().GetKeys(AssetPaths)
108       Перебор — for (const FActorContainerPath& Path : AssetPaths)
110         Если (const TMap<FGuid, TSharedPtr<FWorldPartitionActorDesc>>* DescActorDescs = PropertyOverrideDesc->GetActorDescsPerContainer().Find(Path))
113           Вызывает Asset->PruneStaleActorOverrides(Path, *DescActorDescs)
115         Иначе
118           Вызывает Asset->RemoveContainerOverride(Path)
```

<a id="sym-1362468"></a>

## FLevelInstanceActorDesc::Init

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 126 · function

```
void FLevelInstanceActorDesc::Init(const FWorldPartitionActorDescInitData & DescData)
```

AST · строки 126–135

```
128 Объявляет — AActor* CDO = DescData.NativeClass->GetDefaultObject<AActor>();
129 Объявляет — ILevelInstanceInterface* LevelInstanceCDO = CastChecked<ILevelInstanceInterface>(CDO);
130 Записывает в DesiredRuntimeBehavior значение LevelInstanceCDO->GetDefaultRuntimeBehavior()
132 Вызывает FWorldPartitionActorDesc::Init(DescData)
134 Записывает в bIsChildContainerInstance значение IsChildContainerInstanceInternal()
```

<a id="sym-1362469"></a>

## FLevelInstanceActorDesc::GetChildContainerName

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 137 · function

```
FString FLevelInstanceActorDesc::GetChildContainerName() const
```

AST · строки 137–140

```
139 Возвращает (ULevelInstanceSettings::Get()->IsPropertyOverrideEnabled() && PropertyOverrideAsset.IsValid()) ? PropertyOverrideAsset.ToString() : GetChildContainerPackage().ToString()
```

<a id="sym-1362470"></a>

## FLevelInstanceActorDesc::Equals

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 142 · function

```
bool FLevelInstanceActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

AST · строки 142–156

```
144 Если (FWorldPartitionActorDesc::Equals(Other))
146   Объявляет — const FLevelInstanceActorDesc* LevelInstanceActorDesc = (FLevelInstanceActorDesc*)Other;
148   Возвращает WorldAsset == LevelInstanceActorDesc->WorldAsset && PropertyOverrideAsset == LevelInstanceActorDesc->PropertyOverrideAsset && DesiredRuntimeBehavior == LevelInstanceActorDesc->DesiredRuntimeBehavior && bHasStandaloneHLOD == LevelInstanceActorDesc->bHasStandaloneHLOD
155 Возвращает false
```

<a id="sym-1362471"></a>

## FLevelInstanceActorDesc::UpdateBounds

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 158 · function

```
void FLevelInstanceActorDesc::UpdateBounds()
```

AST · строки 158–165

```
160 Если (UActorDescContainer* ChildContainerPtr = ChildContainer.Get())
162   Вызывает SetRuntimeBounds(UActorDescContainerSubsystem::GetChecked().GetContainerBounds(GetChildContainerName(), false).TransformBy(GetChildContainerTransform()))
163   Вызывает SetEditorBounds(UActorDescContainerSubsystem::GetChecked().GetContainerBounds(GetChildContainerName(), true).TransformBy(GetChildContainerTransform()))
```

<a id="sym-1362472"></a>

## FLevelInstanceActorDesc::RegisterChildContainer

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 167 · function

```
void FLevelInstanceActorDesc::RegisterChildContainer()
```

AST · строки 167–190

```
169 Вызывает check(!ChildContainer.IsValid())
170 Если (IsChildContainerInstance())
172   Если (!PropertyOverrideAsset.IsValid() || !ULevelInstanceSettings::Get()->IsPropertyOverrideEnabled())
174     Записывает в ChildContainer значение UActorDescContainerSubsystem::GetChecked().RegisterContainer({ GetChildContainerName(), GetChildContainerPackage() })
176   Иначе
178     Объявляет — UActorDescContainer::FInitializeParams InitParams(PropertyOverrideAsset.ToString(), PropertyOverrideDesc->GetWorldPackage());
179     Записывает в InitParams.PreInitialize значение [this](UActorDescContainer* InNewContainer) { ULevelInstancePropertyOverrideContainer* OverrideContainer = CastChecked<ULevelInstancePropertyOverrideContainer>(InNewContainer); OverrideContainer->SetPropertyOverrideDesc(PropertyOverrideDesc); }
185     Записывает в ChildContainer значение UActorDescContainerSubsystem::GetChecked().RegisterContainer<ULevelInstancePropertyOverrideContainer>(InitParams)
188   Вызывает UpdateBounds()
```

<a id="sym-1362473"></a>

## FLevelInstanceActorDesc::RegisterChildContainer::__anond16437ca0102

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 180 · function

```
FLevelInstanceActorDesc::RegisterChildContainer::__anond16437ca0102(UActorDescContainer* InNewContainer)
```

Лямбда AST · строки 180–183

```
179 Захват лямбды — [this]
181 Объявляет — ULevelInstancePropertyOverrideContainer* OverrideContainer = CastChecked<ULevelInstancePropertyOverrideContainer>(InNewContainer);
182 Вызывает OverrideContainer->SetPropertyOverrideDesc(PropertyOverrideDesc)
```

<a id="sym-1362474"></a>

## FLevelInstanceActorDesc::UnregisterChildContainer

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 192 · function

```
void FLevelInstanceActorDesc::UnregisterChildContainer()
```

AST · строки 192–199

```
194 Если (UActorDescContainer* ChildContainerPtr = ChildContainer.Get())
196   Вызывает UActorDescContainerSubsystem::GetChecked().UnregisterContainer(ChildContainerPtr)
198 Записывает в ChildContainer значение nullptr
```

<a id="sym-1362475"></a>

## FLevelInstanceActorDesc::SetContainer

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 201 · function

```
void FLevelInstanceActorDesc::SetContainer(UActorDescContainer * InContainer)
```

AST · строки 201–213

```
203 Вызывает FWorldPartitionActorDesc::SetContainer(InContainer)
205 Если (Container)
207   Вызывает RegisterChildContainer()
209 Иначе
211   Вызывает UnregisterChildContainer()
```

<a id="sym-1362476"></a>

## FLevelInstanceActorDesc::IsChildContainerInstance

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 215 · function

```
bool FLevelInstanceActorDesc::IsChildContainerInstance() const
```

AST · строки 215–218

```
217 Возвращает bIsChildContainerInstance
```

<a id="sym-1362477"></a>

## FLevelInstanceActorDesc::IsChildContainerInstanceInternal

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 220 · function

```
bool FLevelInstanceActorDesc::IsChildContainerInstanceInternal() const
```

AST · строки 220–244

```
222 Если (DesiredRuntimeBehavior != ELevelInstanceRuntimeBehavior::Partitioned)
224   Возвращает false
227 Если (GLevelInstanceDebugForceLevelStreaming)
229   Возвращает false
232 Если (WorldAsset.IsNull())
234   Возвращает false
237 Если (!ULevel::GetIsLevelUsingExternalActorsFromPackage(GetChildContainerPackage()) && !ULevel::GetIsLevelUsingActorsDescsFromPackage(GetChildContainerPackage()))
240   Возвращает false
243 Возвращает true
```

<a id="sym-1362478"></a>

## FLevelInstanceActorDesc::GetChildContainerTransform

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 246 · function

```
FTransform FLevelInstanceActorDesc::GetChildContainerTransform() const
```

AST · строки 246–250

```
248 Объявляет — FTransform LevelInstancePivotOffsetTransform = FTransform(ULevel::GetLevelInstancePivotOffsetFromPackage(GetChildContainerPackage()));
249 Возвращает LevelInstancePivotOffsetTransform * ActorTransform
```

<a id="sym-1362479"></a>

## FLevelInstanceActorDesc::GetChildContainerInstance

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 252 · function

```
bool FLevelInstanceActorDesc::GetChildContainerInstance(const FWorldPartitionActorDescInstance * InActorDescInstance,FContainerInstance & OutContainerInstance) const
```

AST · строки 252–266

```
254 Если (UActorDescContainerInstance* ContainerInstance = InActorDescInstance->GetChildContainerInstance())
256   Записывает в OutContainerInstance.ContainerInstance значение ContainerInstance
257   Записывает в OutContainerInstance.ClusterMode значение EContainerClusterMode::Partitioned
260   Записывает в OutContainerInstance.Transform значение GetChildContainerTransform()
262   Возвращает true
265 Возвращает false
```

<a id="sym-1362480"></a>

## FLevelInstanceActorDesc::CheckForErrors

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 268 · function

```
void FLevelInstanceActorDesc::CheckForErrors(const IWorldPartitionActorDescInstanceView * InActorDescView,IStreamingGenerationErrorHandler * ErrorHandler) const
```

AST · строки 268–297

```
270 Вызывает FWorldPartitionActorDesc::CheckForErrors(InActorDescView, ErrorHandler)
272 Объявляет — const FName ChildContainerPackage = InActorDescView->GetChildContainerPackage();
274 Объявляет — FPackagePath WorldAssetPath;
275 Если (!FPackagePath::TryFromPackageName(ChildContainerPackage, WorldAssetPath) || !FPackageName::DoesPackageExist(WorldAssetPath))
277   Вызывает ErrorHandler->OnLevelInstanceInvalidWorldAsset(*InActorDescView, ChildContainerPackage, IStreamingGenerationErrorHandler::ELevelInstanceInvalidReason::WorldAssetNotFound)
279 Иначе
281   Если (!ULevel::GetIsLevelUsingExternalActorsFromPackage(ChildContainerPackage) && !ULevel::GetIsLevelCookedFromPackage(ChildContainerPackage))
283     Если (DesiredRuntimeBehavior != ELevelInstanceRuntimeBehavior::LevelStreaming)
285       Если (!ULevel::GetIsLevelUsingActorsDescsFromPackage(ChildContainerPackage))
287         Вызывает ErrorHandler->OnLevelInstanceInvalidWorldAsset(*InActorDescView, ChildContainerPackage, IStreamingGenerationErrorHandler::ELevelInstanceInvalidReason::WorldAssetDontContainActorsMetadata)
292   Если (!ValidateCircularReference(InActorDescView->GetContainerInstance(), ChildContainerPackage))
294     Вызывает ErrorHandler->OnLevelInstanceInvalidWorldAsset(*InActorDescView, ChildContainerPackage, IStreamingGenerationErrorHandler::ELevelInstanceInvalidReason::CirculalReference)
```

<a id="sym-1362481"></a>

## FLevelInstanceActorDesc::TransferFrom

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 299 · function

```
void FLevelInstanceActorDesc::TransferFrom(const FWorldPartitionActorDesc * From)
```

AST · строки 299–312

```
301 Вызывает FWorldPartitionActorDesc::TransferFrom(From)
303 Объявляет — FLevelInstanceActorDesc* FromLevelInstanceActorDesc = (FLevelInstanceActorDesc*)From;
305 Вызывает RegisterChildContainer()
306 Вызывает FromLevelInstanceActorDesc->UnregisterChildContainer()
308 Если (ULevelInstancePropertyOverrideContainer* OverrideContainer = Cast<ULevelInstancePropertyOverrideContainer>(ChildContainer.Get()))
310   Вызывает OverrideContainer->SetPropertyOverrideDesc(PropertyOverrideDesc)
```

<a id="sym-1362482"></a>

## FLevelInstanceActorDesc::GetLoadedChildWorldPartition

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 314 · function

```
UWorldPartition * FLevelInstanceActorDesc::GetLoadedChildWorldPartition(const FWorldPartitionActorDescInstance * InActorDescInstance) const
```

AST · строки 314–325

```
316 Если (const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(InActorDescInstance->GetActor()))
318   Если (ULevel* LoadedLevel = LevelInstance->GetLoadedLevel())
320     Возвращает LoadedLevel->GetWorldPartition()
324 Возвращает nullptr
```

<a id="sym-1362483"></a>

## FLevelInstanceActorDesc::ValidateCircularReference

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 327 · function

```
bool FLevelInstanceActorDesc::ValidateCircularReference(const UActorDescContainerInstance * InParentContainer,FName InChildContainerPackage)
```

AST · строки 327–341

```
329 Объявляет — const UActorDescContainerInstance* CurrentParentContainerInstance = InParentContainer;
330 Цикл с условием — while (CurrentParentContainerInstance)
332   Если (CurrentParentContainerInstance->GetContainerPackage() == InChildContainerPackage)
335     Возвращает false
337   Записывает в CurrentParentContainerInstance значение Cast<UActorDescContainerInstance>(CurrentParentContainerInstance->GetOuter())
340 Возвращает true
```

<a id="sym-1362484"></a>

## FLevelInstanceActorDesc::CreateChildContainerInstance

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 343 · function

```
UActorDescContainerInstance * FLevelInstanceActorDesc::CreateChildContainerInstance(const FWorldPartitionActorDescInstance * InActorDescInstance) const
```

AST · строки 343–374

```
346 Если (UActorDescContainer* PreviousChildContainer = ChildContainer.Get(); PreviousChildContainer->GetContainerName() != GetChildContainerName())
348   Объявляет — FLevelInstanceActorDesc* NonConstThis = const_cast<FLevelInstanceActorDesc*>(this);
349   Вызывает NonConstThis->UnregisterChildContainer()
350   Вызывает NonConstThis->RegisterChildContainer()
353 Объявляет — UActorDescContainerInstance* ContainerInstance = InActorDescInstance->GetContainerInstance();
354 Если (!ValidateCircularReference(ContainerInstance, InActorDescInstance->GetChildContainerPackage()))
356   Возвращает nullptr
360 Объявляет — ULevelInstanceContainerInstance* ChildContainerInstance = NewObject<ULevelInstanceContainerInstance>(ContainerInstance, NAME_None, RF_Transient);
363 Вызывает ChildContainerInstance->SetOverrideContainerAndAsset(GetChildContainer(), nullptr)
366 Объявляет — const bool bInCreateContainerInstanceHierarchy = true;
367 Объявляет — UActorDescContainerInstance::FInitializeParams InitParams(InActorDescInstance->GetChildContainerPackage(), bInCreateContainerInstanceHierarchy);
368 Вызывает InitParams.SetParent(ContainerInstance, InActorDescInstance->GetGuid()) .SetTransform(GetChildContainerTransform() * ContainerInstance->GetTransform())
371 Вызывает ChildContainerInstance->Initialize(InitParams)
373 Возвращает ChildContainerInstance
```

<a id="sym-1362485"></a>

## FLevelInstanceActorDesc::Serialize

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 376 · function

```
void FLevelInstanceActorDesc::Serialize(FArchive & Ar)
```

AST · строки 376–495

```
378 Вызывает FWorldPartitionActorDesc::Serialize(Ar)
380 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
381 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
382 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
383 Вызывает Ar.UsingCustomVersion(FFortniteSeasonBranchObjectVersion::GUID)
385 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WorldPartitionActorDescSerializeSoftObjectPathSupport)
387   Операция — Ar << TDeltaSerialize<FSoftObjectPath, FName>(WorldAsset, [](FSoftObjectPath& Value, const FName& DeprecatedValue) { Value = FSoftObjectPath(*DeprecatedValue.ToString()); })
392 Иначе
394   Операция — Ar << TDeltaSerialize<FSoftObjectPath>(WorldAsset)
397 Если (!bIsDefaultActorDesc)
399   Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::LargeWorldCoordinates)
401     Объявляет — FTransform3f ActorTransformFlt;
402     Операция — Ar << ActorTransformFlt
403     Записывает в ActorTransform значение FTransform(ActorTransformFlt)
405   Иначе
405     Если (Ar.CustomVer(FFortniteSeasonBranchObjectVersion::GUID) < FFortniteSeasonBranchObjectVersion::WorldPartitionActorDescActorTransformSerialization)
407       Операция — Ar << ActorTransform
411 Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) >= FUE5ReleaseStreamObjectVersion::LevelInstanceSerializeRuntimeBehavior)
413   Операция — Ar << TDeltaSerialize<ELevelInstanceRuntimeBehavior>(DesiredRuntimeBehavior)
415   Если (Ar.IsLoading() && DesiredRuntimeBehavior == ELevelInstanceRuntimeBehavior::Embedded_Deprecated)
417     Записывает в DesiredRuntimeBehavior значение ELevelInstanceRuntimeBehavior::Partitioned
421 Если (!bIsDefaultActorDesc)
423   Если (Ar.IsLoading())
425     Объявляет — const bool bFixupOldVersion = (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::PackedLevelInstanceBoundsFix) && (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::PackedLevelInstanceBoundsFix);
428     Объявляет — const AActor* CDO = GetActorNativeClass()->GetDefaultObject<AActor>();
429     Объявляет — const ILevelInstanceInterface* LevelInstanceCDO = CastChecked<ILevelInstanceInterface>(CDO);
430     Если (WorldAsset.IsValid() && (LevelInstanceCDO->IsLoadingEnabled() || bFixupOldVersion))
432       Если (!IsChildContainerInstance())
434         Объявляет — FBox NewRuntimeBounds;
435         Если (ULevelInstanceSubsystem::GetLevelInstanceBoundsFromPackage(ActorTransform, GetChildContainerPackage(), NewRuntimeBounds))
437           Вызывает SetRuntimeBounds(NewRuntimeBounds)
444 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::WorldPartitionActorFilter)
446   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::LevelInstanceActorDescDeltaSerializeFilter)
448     Операция — Ar << TDeltaSerialize<FWorldPartitionActorFilter>(Filter)
450   Иначе
452     Операция — Ar << Filter
456 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::LevelInstancePropertyOverrides)
458   Объявляет — FString PropertyOverrideAssetString = PropertyOverrideAsset.ToString();
459   Операция — Ar << PropertyOverrideAssetString
461   Если (Ar.IsLoading())
463     Записывает в PropertyOverrideAsset значение FSoftObjectPath(PropertyOverrideAssetString)
464     Вызывает UAssetRegistryHelpers::FixupRedirectedAssetPath(PropertyOverrideAsset)
467   Если (PropertyOverrideAsset.IsValid())
469     Если (Ar.IsLoading())
471       Записывает в PropertyOverrideDesc значение MakeShared<FLevelInstancePropertyOverrideDesc>()
474     Объявляет — FLevelInstancePropertyOverrideDesc* PropertyOverrideDescPtr = PropertyOverrideDesc.Get();
475     Операция — Ar << *PropertyOverrideDescPtr
477     Записывает в PropertyOverrideDescPtr->AssetPath значение PropertyOverrideAsset
478     Записывает в PropertyOverrideDescPtr->PackageName значение ActorPackage
483 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::ResetLevelInstanceHLODRelevancy)
485   Записывает в bActorIsHLODRelevant значение true
488 Если (!bIsDefaultActorDesc)
490   Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) >= FUE5ReleaseStreamObjectVersion::WorldPartitionAddStandaloneHLODSupport)
492     Операция — Ar << bHasStandaloneHLOD
```

<a id="sym-1362486"></a>

## FLevelInstanceActorDesc::Serialize::__anond16437ca0202

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceActorDesc.cpp, строка 388 · function

```
FLevelInstanceActorDesc::Serialize::__anond16437ca0202(FSoftObjectPath& Value, const FName& DeprecatedValue)
```

Лямбда AST · строки 388–390

```
387 Захват лямбды — []
389 Записывает в Value значение FSoftObjectPath(*DeprecatedValue.ToString())
```

<a id="sym-1362487"></a>

## ULevelInstanceContainerInstance::Initialize

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceContainerInstance.cpp, строка 17 · function

```
void ULevelInstanceContainerInstance::Initialize(const FInitializeParams & InParams)
```

AST · строки 17–43

```
19 Вызывает Super::Initialize(InParams)
22 Объявляет — UActorDescContainerInstance* CurrentParentContainerInstance = const_cast<UActorDescContainerInstance*>(GetParentContainerInstance());
23 Цикл с условием — while (CurrentParentContainerInstance)
25   Объявляет — UActorDescContainer* ParentContainer = CurrentParentContainerInstance->GetContainer();
26   Вызывает UActorDescContainerSubsystem::GetChecked().RegisterContainer(ParentContainer)
27   Вызывает ParentContainerReferences.Add(ParentContainer)
28   Записывает в CurrentParentContainerInstance значение const_cast<UActorDescContainerInstance*>(CurrentParentContainerInstance->GetParentContainerInstance())
32 Если (const ULevelInstancePropertyOverrideContainer* LocalOverrideContainer = Cast<ULevelInstancePropertyOverrideContainer>(OverrideContainer))
34   Если (const FLevelInstancePropertyOverrideDesc* PropertyOverrideDesc = LocalOverrideContainer->GetPropertyOverrideDesc())
36     Перебор — for (auto const& [ContainerPath, OverridesPerActor] : PropertyOverrideDesc->GetActorDescsPerContainer())
38       Объявляет — FActorContainerID OverrideContainerID(GetContainerID(), ContainerPath);
39       Вызывает ContainerIDToContainerPath.Add(OverrideContainerID, ContainerPath)
```

<a id="sym-1362488"></a>

## ULevelInstanceContainerInstance::Uninitialize

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceContainerInstance.cpp, строка 45 · function

```
void ULevelInstanceContainerInstance::Uninitialize()
```

AST · строки 45–57

```
47 Вызывает Super::Uninitialize()
49 Если (UActorDescContainerSubsystem* ActorDescContainerSubsystem = UActorDescContainerSubsystem::Get())
51   Перебор — for (UActorDescContainer* ParentContainer : ParentContainerReferences)
53     Вызывает ActorDescContainerSubsystem->UnregisterContainer(ParentContainer)
56 Вызывает ParentContainerReferences.Empty()
```

<a id="sym-1362489"></a>

## ULevelInstanceContainerInstance::SetOverrideContainerAndAsset

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceContainerInstance.cpp, строка 59 · function

```
void ULevelInstanceContainerInstance::SetOverrideContainerAndAsset(UActorDescContainer * InOverrideContainer,ULevelInstancePropertyOverrideAsset * InAsset)
```

AST · строки 59–64

```
61 Вызывает check(!IsInitialized())
62 Записывает в OverrideContainer значение InOverrideContainer
63 Записывает в PropertyOverrideAsset значение InAsset
```

<a id="sym-1362490"></a>

## ULevelInstanceContainerInstance::RegisterContainer

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceContainerInstance.cpp, строка 66 · function

```
void ULevelInstanceContainerInstance::RegisterContainer(const FInitializeParams & InParams)
```

AST · строки 66–77

```
68 Если (OverrideContainer)
70   Вызывает UActorDescContainerSubsystem::GetChecked().RegisterContainer(OverrideContainer)
71   Вызывает Super::SetContainer(OverrideContainer)
73 Иначе
75   Вызывает Super::RegisterContainer(InParams)
```

<a id="sym-1362491"></a>

## ULevelInstanceContainerInstance::UnregisterContainer

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceContainerInstance.cpp, строка 79 · function

```
void ULevelInstanceContainerInstance::UnregisterContainer()
```

AST · строки 79–94

```
81 Если (!IsEngineExitRequested())
83   Если (OverrideContainer)
85     Вызывает UActorDescContainerSubsystem::GetChecked().UnregisterContainer(OverrideContainer)
86     Вызывает Super::SetContainer(nullptr)
88   Иначе
90     Вызывает Super::UnregisterContainer()
93 Записывает в OverrideContainer значение nullptr
```

<a id="sym-1362492"></a>

## ULevelInstanceContainerInstance::GetOverrideActorDesc

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceContainerInstance.cpp, строка 96 · function

```
FWorldPartitionActorDesc * ULevelInstanceContainerInstance::GetOverrideActorDesc(const FGuid & InActorGuid,const FActorContainerPath & InContainerPath) const
```

AST · строки 96–115

```
98 Если (const ULevelInstanceContainerInstance* ParentLevelInstanceContainer = Cast<ULevelInstanceContainerInstance>(GetParentContainerInstance()))
100   Объявляет — FActorContainerPath ContainerPath;
101   Вызывает ContainerPath.ContainerGuids.Add(ContainerActorGuid)
102   Вызывает ContainerPath.ContainerGuids.Append(InContainerPath.ContainerGuids)
103   Если (FWorldPartitionActorDesc* OverrideActorDesc = ParentLevelInstanceContainer->GetOverrideActorDesc(InActorGuid, ContainerPath))
105     Возвращает OverrideActorDesc
109 Если (const ULevelInstancePropertyOverrideContainer* CurrentOverrideContainer = Cast<const ULevelInstancePropertyOverrideContainer>(GetContainer()))
111   Возвращает CurrentOverrideContainer->GetOverrideActorDesc(InActorGuid, InContainerPath)
114 Возвращает nullptr
```

<a id="sym-1362493"></a>

## ULevelInstanceContainerInstance::GetActorDesc

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceContainerInstance.cpp, строка 117 · function

```
FWorldPartitionActorDesc * ULevelInstanceContainerInstance::GetActorDesc(const FGuid & InActorGuid) const
```

AST · строки 117–127

```
120 Если (FWorldPartitionActorDesc* OverrideActorDesc = GetOverrideActorDesc(InActorGuid))
122   Возвращает OverrideActorDesc
126 Возвращает Super::GetActorDesc(InActorGuid)
```

<a id="sym-1362494"></a>

## ULevelInstanceContainerInstance::GetActorDescChecked

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceContainerInstance.cpp, строка 129 · function

```
FWorldPartitionActorDesc * ULevelInstanceContainerInstance::GetActorDescChecked(const FGuid & InActorGuid) const
```

AST · строки 129–137

```
131 Если (FWorldPartitionActorDesc* OverrideActorDesc = GetOverrideActorDesc(InActorGuid))
133   Возвращает OverrideActorDesc
136 Возвращает Super::GetActorDescChecked(InActorGuid)
```

<a id="sym-1362495"></a>

## ULevelInstanceContainerInstance::GetPropertyOverridesForActor

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceContainerInstance.cpp, строка 139 · function

```
void ULevelInstanceContainerInstance::GetPropertyOverridesForActor(const FActorContainerID & InContainerID,const FGuid & InActorGuid,TArray<FWorldPartitionRuntimeCellPropertyOverride> & OutPropertyOverrides) const
```

AST · строки 139–170

```
141 Если (!ULevelInstanceSettings::Get()->IsPropertyOverrideEnabled())
143   Завершает вызов без значения
146 Если (const FActorContainerPath* FoundContainerPath = ContainerIDToContainerPath.Find(InContainerID))
148   Объявляет — const ULevelInstancePropertyOverrideContainer* LocalOverrideContainer = Cast<ULevelInstancePropertyOverrideContainer>(OverrideContainer);
149   Вызывает check(LocalOverrideContainer)
151   Объявляет — const FLevelInstancePropertyOverrideDesc* PropertyOverrideDesc = LocalOverrideContainer->GetPropertyOverrideDesc();
152   Вызывает check(PropertyOverrideDesc)
154   Объявляет — const TMap<FGuid, TSharedPtr<FWorldPartitionActorDesc>>& OverridesPerActor = PropertyOverrideDesc->GetActorDescsPerContainer().FindChecked(*FoundContainerPath);
157   Если (OverridesPerActor.Contains(InActorGuid))
162     Вызывает OutPropertyOverrides.Add({GetContainerID(), PropertyOverrideDesc->GetAssetPath().ToString(), PropertyOverrideDesc->GetAssetPackage(), *FoundContainerPath })
166 Если (const ULevelInstanceContainerInstance* ParentLevelInstanceContainer = Cast<ULevelInstanceContainerInstance>(GetParentContainerInstance()))
168   Вызывает ParentLevelInstanceContainer->GetPropertyOverridesForActor(InContainerID, InActorGuid, OutPropertyOverrides)
```

<a id="sym-1362496"></a>

## ULevelInstanceContainerInstance::GetPropertyOverridesForActor

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstanceContainerInstance.cpp, строка 172 · function

```
void ULevelInstanceContainerInstance::GetPropertyOverridesForActor(const FActorContainerID & InContainerID,const FActorContainerID & InContextContainerID,const FGuid & InActorGuid,TArray<FLevelInstanceActorPropertyOverride> & OutPropertyOverrides) const
```

AST · строки 172–214

```
174 Если (!ULevelInstanceSettings::Get()->IsPropertyOverrideEnabled())
176   Завершает вызов без значения
182 Если (GetContainerID() == InContextContainerID)
184   Завершает вызов без значения
187 Если (ULevelInstancePropertyOverrideAsset* PropertyOverrideAssetPtr = PropertyOverrideAsset.Get())
189   Если (const FActorContainerPath* FoundContainerPath = ContainerIDToContainerPath.Find(InContainerID))
191     Если (const FContainerPropertyOverride* FoundContainerOverride = PropertyOverrideAssetPtr->GetPropertyOverridesPerContainer().Find(*FoundContainerPath))
193       Если (const FActorPropertyOverride* FoundActorOverride = FoundContainerOverride->ActorOverrides.Find(InActorGuid))
195         Если (const UActorDescContainerInstance* ParentContainerInstancePtr = ParentContainerInstance.Get())
197           Если (const FWorldPartitionActorDescInstance* ParentActorDescInstance = ParentContainerInstance->GetActorDescInstance(GetContainerActorGuid()))
199             Если (const ILevelInstanceInterface* ParentLevelInstance = Cast<ILevelInstanceInterface>(ParentActorDescInstance->GetActor()))
201               Вызывает OutPropertyOverrides.Add(FLevelInstanceActorPropertyOverride(ParentLevelInstance->GetLevelInstanceID(), FoundActorOverride))
210 Если (const ULevelInstanceContainerInstance* ParentLevelInstanceContainer = Cast<ULevelInstanceContainerInstance>(GetParentContainerInstance()))
212   Вызывает ParentLevelInstanceContainer->GetPropertyOverridesForActor(InContainerID, InContextContainerID, InActorGuid, OutPropertyOverrides)
```

<a id="sym-1362497"></a>

## ULevelInstancePropertyOverrideContainer::Initialize

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 15 · function

```
void ULevelInstancePropertyOverrideContainer::Initialize(const FInitializeParams & InitParams)
```

AST · строки 15–179

```
18 Если (InitParams.PreInitialize)
20   Вызывает InitParams.PreInitialize(this)
23 Вызывает check(PropertyOverrideDesc)
24 Вызывает check(GetBaseContainer())
25 Вызывает check(GetBaseContainer()->GetContainerPackage() == InitParams.PackageName)
27 Вызывает SetIsProxy()
30 Записывает в ContainerPackageName значение GetBaseContainer()->GetContainerPackage()
31 Записывает в ContentBundleGuid значение GetBaseContainer()->GetContentBundleGuid()
32 Записывает в ExternalDataLayerAsset значение GetBaseContainer()->GetExternalDataLayerAsset()
34 Объявляет — TMap<FWorldPartitionActorDesc*, UActorDescContainer*> OverrideDescToBaseContainer;
35 Объявляет — auto CloneActorDesc = [this, &OverrideDescToBaseContainer](FWorldPartitionActorDesc* InActorDesc, const FActorContainerPath& InContainerPath) { if (!GetOverrideActorDesc(InActorDesc->GetGuid(), InContainerPath)) { // Clone actordesc UClass* ActorNativeClass = InActorDesc->GetActorNativeClass(); if (ensure(ActorNativeClass)) { TUniquePtr<FWorldPartitionActorDesc> NewActorDesc(AActor::StaticCreateClassActorDesc(ActorNativeClass)); FWorldPartitionActorDescInitData ActorDescInitData = FWorldPartitionActorDescInitData() .SetNativeClass(ActorNativeClass) .SetPackageName(InActorDesc->GetActorPackage()) .SetActorPath(InActorDesc->GetActorSoftPath()); InActorDesc->SerializeTo(ActorDescInitData.GetSerializedData()); NewActorDesc->Init(ActorDescInitData); check(NewActorDesc->Equals(InActorDesc)); // Set Container check(!NewActorDesc->GetContainer()); NewActorDesc->SetContainer(this); OverrideDescToBaseContainer.Emplace(NewActorDesc.Get(), InActorDesc->GetContainer()); TMap<FGuid, TUniquePtr<FWorldPartitionActorDesc>>& TransientOverridesMap = PerContainerTransientOverrideActorDescs.FindOrAdd(InContainerPath); TransientOverridesMap.Emplace(NewActorDesc->GetGuid(), MoveTemp(NewActorDesc)); } } };
64 Объявляет — TArray<FActorContainerPath> StalePaths;
66 Объявляет — TMap<FActorContainerPath, UActorDescContainer*> BaseContainers;
67 Перебор — for (const auto& ActorDescsPerContainerElement : PropertyOverrideDesc->ActorDescsPerContainer)
69   Объявляет — const FActorContainerPath& ContainerPath = ActorDescsPerContainerElement.Key;
70   Объявляет — UActorDescContainer* BaseContainer = const_cast<UActorDescContainer *>(PropertyOverrideDesc->GetBaseContainer(GetBaseContainer(), ContainerPath));
71   Если (BaseContainer)
73     Если (ActorDescsPerContainerElement.Value.IsEmpty())
76       Вызывает StalePaths.Add(ContainerPath)
77       Переходит к следующей итерации — continue;
80     Вызывает check(BaseContainer->IsInitialized())
81     Вызывает BaseContainers.Emplace(ContainerPath, BaseContainer)
83     Перебор — for (const auto& ActorDescsMapElement : ActorDescsPerContainerElement.Value)
85       Объявляет — const TSharedPtr<FWorldPartitionActorDesc>& OverrideActorDesc = ActorDescsMapElement.Value;
86       Вызывает OverrideDescToBaseContainer.Emplace(OverrideActorDesc.Get(), BaseContainer)
88       Объявляет — FWorldPartitionActorDesc* BaseActorDesc = BaseContainer->GetActorDesc(OverrideActorDesc->GetGuid());
89       Если (ensure(BaseActorDesc))
92         Если (!OverrideActorDesc->GetActorTransformRelative().Equals(BaseActorDesc->GetActorTransformRelative()))
97           Вызывает BaseContainer->ForEachChildActorDesc(OverrideActorDesc->GetGuid(), [this, &CloneActorDesc, &ContainerPath, BaseContainer](const FGuid& ChildActorGuid) { if (FWorldPartitionActorDesc* ChildActorDesc = BaseContainer->GetActorDesc(ChildActorGuid)) { CloneActorDesc(ChildActorDesc, ContainerPath); } })
108   Иначе
113     Вызывает StalePaths.Add(ContainerPath)
119 Если (StalePaths.Num() > 0)
121   Перебор — for (const FActorContainerPath& StalePath : StalePaths)
123     Вызывает PropertyOverrideDesc->ActorDescsPerContainer.Remove(StalePath)
125   Вызывает UE_LOG(LogWorldPartition, Verbose, TEXT("[%s] Healed %d stale path(s)."), *PropertyOverrideDesc->GetContainerName(), StalePaths.Num())
128 Объявляет — auto UpdateActorToWorld = [this, &OverrideDescToBaseContainer](const FGuid& InActorGuid, const FActorContainerPath& InContainerPath) { if (FWorldPartitionActorDesc* MutableActorDesc = GetOverrideActorDesc(InActorGuid, InContainerPath)) { FTransform ParentTransform = FTransform::Identity; if (MutableActorDesc->GetParentActor().IsValid()) { const FWorldPartitionActorDesc* ParentActorDesc = GetOverrideActorDesc(MutableActorDesc->GetParentActor(), InContainerPath); if (!ParentActorDesc) { // Parent actor is not part of overrides, find it in MutableActorDesc's associated container
					UActorDescContainer* MutableActorDescContainer = OverrideDescToBaseContainer.FindChecked(MutableActorDesc);
					ParentActorDesc = MutableActorDescContainer->GetActorDesc(MutableActorDesc->GetParentActor());
				}
				if (ensure(ParentActorDesc))
				{
					ParentTransform = ParentActorDesc->GetActorTransform();
				}
			}

			// Always pass parent transform (even when Identity) because we don't want UpdateActorToWorld to resolve // the parent by itself, as it misses the context (InContainerPath) to properly resolve the actordesc. UpdateActorDesc(MutableActorDesc, [&ParentTransform](FWorldPartitionActorDesc* ActorDesc) { ActorDesc->UpdateActorToWorld(&ParentTransform); } ); } };
159 Перебор — for (const auto& BaseContainerElement : BaseContainers)
161   Объявляет — const FActorContainerPath& ContainerPath = BaseContainerElement.Key;
162   Объявляет — UActorDescContainer* BaseContainer = BaseContainerElement.Value;
165   Цикл — for (FActorDescList::TIterator<> ActorDescIterator(BaseContainer); ActorDescIterator; ++ActorDescIterator)
167     Объявляет — FWorldPartitionActorDesc* ActorDesc = *ActorDescIterator;
168     Если (!ActorDesc->GetParentActor().IsValid())
170       Вызывает UpdateActorToWorld(ActorDesc->GetGuid(), ContainerPath)
171       Вызывает BaseContainer->ForEachChildActorDesc(ActorDesc->GetGuid(), [this, &UpdateActorToWorld, &ContainerPath](const FGuid& ChildActorGuid) { UpdateActorToWorld(ChildActorGuid, ContainerPath); })
178 Записывает в bContainerInitialized значение true
```

<a id="sym-1362498"></a>

## ULevelInstancePropertyOverrideContainer::Initialize::__anon7c64ed3a0102

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 36 · function

```
ULevelInstancePropertyOverrideContainer::Initialize::__anon7c64ed3a0102(FWorldPartitionActorDesc* InActorDesc, const FActorContainerPath& InContainerPath)
```

Лямбда AST · строки 36–61

```
35 Захват лямбды — [this, &OverrideDescToBaseContainer]
37 Если (!GetOverrideActorDesc(InActorDesc->GetGuid(), InContainerPath))
40   Объявляет — UClass* ActorNativeClass = InActorDesc->GetActorNativeClass();
41   Если (ensure(ActorNativeClass))
43     Объявляет — TUniquePtr<FWorldPartitionActorDesc> NewActorDesc(AActor::StaticCreateClassActorDesc(ActorNativeClass));
44     Объявляет — FWorldPartitionActorDescInitData ActorDescInitData = FWorldPartitionActorDescInitData() .SetNativeClass(ActorNativeClass) .SetPackageName(InActorDesc->GetActorPackage()) .SetActorPath(InActorDesc->GetActorSoftPath());
48     Вызывает InActorDesc->SerializeTo(ActorDescInitData.GetSerializedData())
49     Вызывает NewActorDesc->Init(ActorDescInitData)
50     Вызывает check(NewActorDesc->Equals(InActorDesc))
53     Вызывает check(!NewActorDesc->GetContainer())
54     Вызывает NewActorDesc->SetContainer(this)
56     Вызывает OverrideDescToBaseContainer.Emplace(NewActorDesc.Get(), InActorDesc->GetContainer())
57     Объявляет — TMap<FGuid, TUniquePtr<FWorldPartitionActorDesc>>& TransientOverridesMap = PerContainerTransientOverrideActorDescs.FindOrAdd(InContainerPath);
58     Вызывает TransientOverridesMap.Emplace(NewActorDesc->GetGuid(), MoveTemp(NewActorDesc))
```

<a id="sym-1362499"></a>

## ULevelInstancePropertyOverrideContainer::Initialize::__anon7c64ed3a0202

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 98 · function

```
ULevelInstancePropertyOverrideContainer::Initialize::__anon7c64ed3a0202(const FGuid& ChildActorGuid)
```

Лямбда AST · строки 98–103

```
97 Захват лямбды — [this, &CloneActorDesc, &ContainerPath, BaseContainer]
99 Если (FWorldPartitionActorDesc* ChildActorDesc = BaseContainer->GetActorDesc(ChildActorGuid))
101   Вызывает CloneActorDesc(ChildActorDesc, ContainerPath)
```

<a id="sym-1362500"></a>

## ULevelInstancePropertyOverrideContainer::Initialize::__anon7c64ed3a0302

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 129 · function

```
ULevelInstancePropertyOverrideContainer::Initialize::__anon7c64ed3a0302(const FGuid& InActorGuid, const FActorContainerPath& InContainerPath)
```

Лямбда AST · строки 129–157

```
128 Захват лямбды — [this, &OverrideDescToBaseContainer]
130 Если (FWorldPartitionActorDesc* MutableActorDesc = GetOverrideActorDesc(InActorGuid, InContainerPath))
132   Объявляет — FTransform ParentTransform = FTransform::Identity;
133   Если (MutableActorDesc->GetParentActor().IsValid())
135     Объявляет — const FWorldPartitionActorDesc* ParentActorDesc = GetOverrideActorDesc(MutableActorDesc->GetParentActor(), InContainerPath);
136     Если (!ParentActorDesc)
139       Объявляет — UActorDescContainer* MutableActorDescContainer = OverrideDescToBaseContainer.FindChecked(MutableActorDesc);
140       Записывает в ParentActorDesc значение MutableActorDescContainer->GetActorDesc(MutableActorDesc->GetParentActor())
142     Если (ensure(ParentActorDesc))
144       Записывает в ParentTransform значение ParentActorDesc->GetActorTransform()
150   Вызывает UpdateActorDesc(MutableActorDesc, [&ParentTransform](FWorldPartitionActorDesc* ActorDesc) { ActorDesc->UpdateActorToWorld(&ParentTransform); } )
```

<a id="sym-1362501"></a>

## ULevelInstancePropertyOverrideContainer::Initialize::__anon7c64ed3a0302::__anon7c64ed3a0402

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 152 · function

```
ULevelInstancePropertyOverrideContainer::Initialize::__anon7c64ed3a0302::__anon7c64ed3a0402(FWorldPartitionActorDesc* ActorDesc)
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — [&ParentTransform]
153 Вызывает ActorDesc->UpdateActorToWorld(&ParentTransform)
```

<a id="sym-1362502"></a>

## ULevelInstancePropertyOverrideContainer::Initialize::__anon7c64ed3a0502

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 172 · function

```
ULevelInstancePropertyOverrideContainer::Initialize::__anon7c64ed3a0502(const FGuid& ChildActorGuid)
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — [this, &UpdateActorToWorld, &ContainerPath]
173 Вызывает UpdateActorToWorld(ChildActorGuid, ContainerPath)
```

<a id="sym-1362503"></a>

## ULevelInstancePropertyOverrideContainer::Uninitialize

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 181 · function

```
void ULevelInstancePropertyOverrideContainer::Uninitialize()
```

AST · строки 181–192

```
184 Если (bContainerInitialized)
187   Вызывает UnregisterBaseContainerDelegates()
188   Записывает в PropertyOverrideDesc значение nullptr
189   Вызывает PerContainerTransientOverrideActorDescs.Reset()
190   Записывает в bContainerInitialized значение false
```

<a id="sym-1362504"></a>

## ULevelInstancePropertyOverrideContainer::GetProxyActorsByGuid

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 194 · function

```
FActorDescList::FGuidActorDescMap & ULevelInstancePropertyOverrideContainer::GetProxyActorsByGuid() const
```

Границы Ctags · строки 194–197

```
196 Возвращает GetBaseContainer()->GetActorsByGuid()
```

<a id="sym-1362505"></a>

## ULevelInstancePropertyOverrideContainer::GetBaseContainer

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 199 · function

```
UActorDescContainer * ULevelInstancePropertyOverrideContainer::GetBaseContainer() const
```

AST · строки 199–203

```
201 Вызывает check(PropertyOverrideDesc)
202 Возвращает PropertyOverrideDesc->GetBaseContainer()
```

<a id="sym-1362506"></a>

## ULevelInstancePropertyOverrideContainer::SetPropertyOverrideDesc

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 205 · function

```
void ULevelInstancePropertyOverrideContainer::SetPropertyOverrideDesc(const TSharedPtr<FLevelInstancePropertyOverrideDesc> & InPropertyOverrideDesc)
```

AST · строки 205–224

```
207 Если (PropertyOverrideDesc == InPropertyOverrideDesc)
209   Завершает вызов без значения
211 Вызывает check(InPropertyOverrideDesc)
213 Если (PropertyOverrideDesc)
215   Вызывает UnregisterBaseContainerDelegates()
218 Вызывает check(!PropertyOverrideDesc || (GetContainerName() == InPropertyOverrideDesc->GetContainerName()))
220 Записывает в PropertyOverrideDesc значение InPropertyOverrideDesc
221 Вызывает PropertyOverrideDesc->SetContainerForActorDescs(this)
223 Вызывает RegisterBaseContainerDelegates()
```

<a id="sym-1362507"></a>

## ULevelInstancePropertyOverrideContainer::UnregisterBaseContainerDelegates

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 226 · function

```
void ULevelInstancePropertyOverrideContainer::UnregisterBaseContainerDelegates()
```

AST · строки 226–235

```
228 Вызывает check(PropertyOverrideDesc)
229 Объявляет — UActorDescContainer* BaseContainer = GetBaseContainer();
230 Вызывает check(BaseContainer)
231 Вызывает BaseContainer->OnActorDescRemovedEvent.RemoveAll(this)
232 Вызывает BaseContainer->OnActorDescPreUpdateEvent.RemoveAll(this)
233 Вызывает BaseContainer->OnActorDescUpdatingEvent.RemoveAll(this)
234 Вызывает BaseContainer->OnActorDescUpdatedEvent.RemoveAll(this)
```

<a id="sym-1362508"></a>

## ULevelInstancePropertyOverrideContainer::RegisterBaseContainerDelegates

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 237 · function

```
void ULevelInstancePropertyOverrideContainer::RegisterBaseContainerDelegates()
```

AST с фрагментами · строки 237–246

```
239 Вызывает check(PropertyOverrideDesc)
240 Объявляет — UActorDescContainer* BaseContainer = PropertyOverrideDesc->GetBaseContainer();
241 Вызывает check(BaseContainer)
242 Вызывает BaseContainer->OnActorDescRemovedEvent.AddUObject(this, &ULevelInstancePropertyOverrideContainer::OnBaseContainerActorDescRemoved)
243 Вызывает BaseContainer->OnActorDescPreUpdateEvent.AddUObject(this, &ULevelInstancePropertyOverrideContainer::OnBaseContainerActorDescPreUpdate)
244 Вызывает BaseContainer->OnActorDescUpdatingEvent.AddUObject(this, &ULevelInstancePropertyOverrideContainer::OnBaseContainerActorDescUpdating)
245 Вызывает BaseContainer->OnActorDescUpdatedEvent.AddUObject(this, &ULevelInstancePropertyOverrideContainer::OnBaseContainerActorDescUpdated)
```

<a id="sym-1362509"></a>

## ULevelInstancePropertyOverrideContainer::OnBaseContainerActorDescRemoved

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 248 · function

```
void ULevelInstancePropertyOverrideContainer::OnBaseContainerActorDescRemoved(FWorldPartitionActorDesc * InActorDesc)
```

Передаёт управление OnActorDescRemoved с аргументами InActorDesc. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает OnActorDescRemoved(InActorDesc)
```

<a id="sym-1362510"></a>

## ULevelInstancePropertyOverrideContainer::OnBaseContainerActorDescPreUpdate

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 253 · function

```
void ULevelInstancePropertyOverrideContainer::OnBaseContainerActorDescPreUpdate(FWorldPartitionActorDesc * InActorDesc)
```

Передаёт управление OnActorDescPreUpdate с аргументами InActorDesc. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает OnActorDescPreUpdate(InActorDesc)
```

<a id="sym-1362511"></a>

## ULevelInstancePropertyOverrideContainer::OnBaseContainerActorDescUpdating

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 258 · function

```
void ULevelInstancePropertyOverrideContainer::OnBaseContainerActorDescUpdating(FWorldPartitionActorDesc * InActorDesc)
```

Передаёт управление OnActorDescUpdating с аргументами InActorDesc. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает OnActorDescUpdating(InActorDesc)
```

<a id="sym-1362512"></a>

## ULevelInstancePropertyOverrideContainer::OnBaseContainerActorDescUpdated

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 263 · function

```
void ULevelInstancePropertyOverrideContainer::OnBaseContainerActorDescUpdated(FWorldPartitionActorDesc * InActorDesc)
```

Передаёт управление OnActorDescUpdated с аргументами InActorDesc. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает OnActorDescUpdated(InActorDesc)
```

<a id="sym-1362513"></a>

## ULevelInstancePropertyOverrideContainer::GetContainerName

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 268 · function

```
FString ULevelInstancePropertyOverrideContainer::GetContainerName() const
```

AST · строки 268–272

```
270 Вызывает check(PropertyOverrideDesc)
271 Возвращает PropertyOverrideDesc->GetContainerName()
```

<a id="sym-1362514"></a>

## ULevelInstancePropertyOverrideContainer::GetActorDesc

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 274 · function

```
FWorldPartitionActorDesc * ULevelInstancePropertyOverrideContainer::GetActorDesc(const FGuid & InActorGuid)
```

AST · строки 274–289

```
278 Если (FWorldPartitionActorDesc* BaseActorDesc = GetBaseContainer()->GetActorDesc(InActorGuid))
280   Если (FWorldPartitionActorDesc* OverrideActorDesc = GetOverrideActorDesc(InActorGuid))
282     Возвращает OverrideActorDesc
285   Возвращает BaseActorDesc
288 Возвращает nullptr
```

<a id="sym-1362515"></a>

## ULevelInstancePropertyOverrideContainer::GetActorDesc

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 291 · function

```
const FWorldPartitionActorDesc * ULevelInstancePropertyOverrideContainer::GetActorDesc(const FGuid & InActorGuid) const
```

AST · строки 291–294

```
293 Возвращает const_cast<ULevelInstancePropertyOverrideContainer*>(this)->GetActorDesc(InActorGuid)
```

<a id="sym-1362516"></a>

## ULevelInstancePropertyOverrideContainer::GetActorDescChecked

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 296 · function

```
FWorldPartitionActorDesc & ULevelInstancePropertyOverrideContainer::GetActorDescChecked(const FGuid & InActorGuid)
```

Границы Ctags · строки 296–304

```
298 Если (FWorldPartitionActorDesc* OverrideActorDesc = GetOverrideActorDesc(InActorGuid))
300   Возвращает *OverrideActorDesc
303 Возвращает GetBaseContainer()->GetActorDescChecked(InActorGuid)
```

<a id="sym-1362517"></a>

## ULevelInstancePropertyOverrideContainer::GetActorDescChecked

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 306 · function

```
const FWorldPartitionActorDesc & ULevelInstancePropertyOverrideContainer::GetActorDescChecked(const FGuid & InActorGuid) const
```

Границы Ctags · строки 306–309

```
308 Возвращает const_cast<ULevelInstancePropertyOverrideContainer*>(this)->GetActorDescChecked(InActorGuid)
```

<a id="sym-1362518"></a>

## ULevelInstancePropertyOverrideContainer::GetActorDescByPath

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 311 · function

```
const FWorldPartitionActorDesc * ULevelInstancePropertyOverrideContainer::GetActorDescByPath(const FString & InActorPath) const
```

AST · строки 311–324

```
313 Если (const FWorldPartitionActorDesc* BaseActorDesc = GetBaseContainer()->GetActorDescByPath(InActorPath))
315   Если (const FWorldPartitionActorDesc* OverrideActorDesc = GetOverrideActorDesc(BaseActorDesc->GetGuid()))
317     Возвращает OverrideActorDesc
320   Возвращает BaseActorDesc
323 Возвращает nullptr
```

<a id="sym-1362519"></a>

## ULevelInstancePropertyOverrideContainer::GetActorDescByPath

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 326 · function

```
const FWorldPartitionActorDesc * ULevelInstancePropertyOverrideContainer::GetActorDescByPath(const FSoftObjectPath & InActorPath) const
```

AST · строки 326–329

```
328 Возвращает GetActorDescByPath(InActorPath.ToString())
```

<a id="sym-1362520"></a>

## ULevelInstancePropertyOverrideContainer::GetActorDescByName

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 331 · function

```
const FWorldPartitionActorDesc * ULevelInstancePropertyOverrideContainer::GetActorDescByName(FName InActorName) const
```

AST · строки 331–344

```
333 Если (const FWorldPartitionActorDesc* BaseActorDesc = GetBaseContainer()->GetActorDescByName(InActorName))
335   Если (const FWorldPartitionActorDesc* OverrideActorDesc = GetOverrideActorDesc(BaseActorDesc->GetGuid()))
337     Возвращает OverrideActorDesc
340   Возвращает BaseActorDesc
343 Возвращает nullptr
```

<a id="sym-1362521"></a>

## ULevelInstancePropertyOverrideContainer::GetOverrideActorDesc

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 346 · function

```
FWorldPartitionActorDesc * ULevelInstancePropertyOverrideContainer::GetOverrideActorDesc(const FGuid & InActorGuid,const FActorContainerPath & InContainerPath) const
```

AST · строки 346–355

```
348 Вызывает check(PropertyOverrideDesc)
349 Объявляет — FWorldPartitionActorDesc* Desc = PropertyOverrideDesc->GetOverrideActorDesc(InActorGuid, InContainerPath);
350 Если (!Desc)
352   Записывает в Desc значение GetTransientOverrideActorDesc(InActorGuid, InContainerPath)
354 Возвращает Desc
```

<a id="sym-1362522"></a>

## ULevelInstancePropertyOverrideContainer::GetTransientOverrideActorDesc

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.cpp, строка 357 · function

```
FWorldPartitionActorDesc * ULevelInstancePropertyOverrideContainer::GetTransientOverrideActorDesc(const FGuid & InActorGuid,const FActorContainerPath & InContainerPath) const
```

AST · строки 357–367

```
359 Если (const TMap<FGuid, TUniquePtr<FWorldPartitionActorDesc>>* ActorDescs = PerContainerTransientOverrideActorDescs.Find(InContainerPath))
361   Если (const TUniquePtr<FWorldPartitionActorDesc>* ActorDesc = ActorDescs->Find(InActorGuid))
363     Возвращает ActorDesc->Get()
366 Возвращает nullptr
```

<a id="sym-1362523"></a>

## ULevelInstancePropertyOverrideContainer::ULevelInstancePropertyOverrideContainer

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 25 · function

```
ULevelInstancePropertyOverrideContainer::ULevelInstancePropertyOverrideContainer()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1362524"></a>

## ULevelInstancePropertyOverrideContainer::~ULevelInstancePropertyOverrideContainer

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 26 · prototype

```
ULevelInstancePropertyOverrideContainer::~ULevelInstancePropertyOverrideContainer()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1362525"></a>

## ULevelInstancePropertyOverrideContainer::Initialize

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 31 · prototype

```
void ULevelInstancePropertyOverrideContainer::Initialize(const FInitializeParams & InitParams)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362497)

Комментарий исходника

```
~ Begin UActorDescContainer Interface
```

<a id="sym-1362526"></a>

## ULevelInstancePropertyOverrideContainer::Uninitialize

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 32 · prototype

```
void ULevelInstancePropertyOverrideContainer::Uninitialize()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362503)

<a id="sym-1362527"></a>

## ULevelInstancePropertyOverrideContainer::GetContainerName

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 34 · prototype

```
FString ULevelInstancePropertyOverrideContainer::GetContainerName() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362513)

<a id="sym-1362528"></a>

## ULevelInstancePropertyOverrideContainer::GetActorDesc

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 36 · prototype

```
FWorldPartitionActorDesc * ULevelInstancePropertyOverrideContainer::GetActorDesc(const FGuid & InActorGuid)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362514)

<a id="sym-1362529"></a>

## ULevelInstancePropertyOverrideContainer::GetActorDesc

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 37 · prototype

```
const FWorldPartitionActorDesc * ULevelInstancePropertyOverrideContainer::GetActorDesc(const FGuid & InActorGuid) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362515)

<a id="sym-1362530"></a>

## ULevelInstancePropertyOverrideContainer::GetActorDescChecked

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 39 · prototype

```
FWorldPartitionActorDesc & ULevelInstancePropertyOverrideContainer::GetActorDescChecked(const FGuid & InActorGuid)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362516)

<a id="sym-1362531"></a>

## ULevelInstancePropertyOverrideContainer::GetActorDescChecked

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 40 · prototype

```
const FWorldPartitionActorDesc & ULevelInstancePropertyOverrideContainer::GetActorDescChecked(const FGuid & InActorGuid) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362517)

<a id="sym-1362532"></a>

## ULevelInstancePropertyOverrideContainer::GetActorDescByPath

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 42 · prototype

```
const FWorldPartitionActorDesc * ULevelInstancePropertyOverrideContainer::GetActorDescByPath(const FString & InActorPath) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362518)

<a id="sym-1362533"></a>

## ULevelInstancePropertyOverrideContainer::GetActorDescByPath

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 43 · prototype

```
const FWorldPartitionActorDesc * ULevelInstancePropertyOverrideContainer::GetActorDescByPath(const FSoftObjectPath & InActorPath) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362519)

<a id="sym-1362534"></a>

## ULevelInstancePropertyOverrideContainer::GetActorDescByName

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 44 · prototype

```
const FWorldPartitionActorDesc * ULevelInstancePropertyOverrideContainer::GetActorDescByName(FName InActorName) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362520)

<a id="sym-1362535"></a>

## ULevelInstancePropertyOverrideContainer::GetOverrideActorDesc

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 51 · prototype

```
FWorldPartitionActorDesc * ULevelInstancePropertyOverrideContainer::GetOverrideActorDesc(const FGuid & InActorGuid,const FActorContainerPath & InContainerPath=FActorContainerPath ()) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362521)

<a id="sym-1362536"></a>

## ULevelInstancePropertyOverrideContainer::GetTransientOverrideActorDesc

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 52 · prototype

```
FWorldPartitionActorDesc * ULevelInstancePropertyOverrideContainer::GetTransientOverrideActorDesc(const FGuid & InActorGuid,const FActorContainerPath & InContainerPath=FActorContainerPath ()) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362522)

<a id="sym-1362537"></a>

## ULevelInstancePropertyOverrideContainer::SetPropertyOverrideDesc

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 54 · prototype

```
void ULevelInstancePropertyOverrideContainer::SetPropertyOverrideDesc(const TSharedPtr<FLevelInstancePropertyOverrideDesc> & InPropertyOverrideDesc)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362506)

<a id="sym-1362538"></a>

## ULevelInstancePropertyOverrideContainer::GetPropertyOverrideDesc

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 55 · function

```
const FLevelInstancePropertyOverrideDesc * ULevelInstancePropertyOverrideContainer::GetPropertyOverrideDesc() const
```

Возвращает результат PropertyOverrideDesc.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает PropertyOverrideDesc.Get()
```

<a id="sym-1362539"></a>

## ULevelInstancePropertyOverrideContainer::GetProxyActorsByGuid

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 58 · prototype

```
FGuidActorDescMap & ULevelInstancePropertyOverrideContainer::GetProxyActorsByGuid() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362504)

Комментарий исходника

```
~ Begin UActorDescContainer Interface
```

<a id="sym-1362540"></a>

## ULevelInstancePropertyOverrideContainer::ShouldRegisterDelegates

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 59 · function

```
bool ULevelInstancePropertyOverrideContainer::ShouldRegisterDelegates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–59

```
59 Возвращает false
```

<a id="sym-1362541"></a>

## ULevelInstancePropertyOverrideContainer::RegisterBaseContainerDelegates

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 62 · prototype

```
void ULevelInstancePropertyOverrideContainer::RegisterBaseContainerDelegates()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362508)

<a id="sym-1362542"></a>

## ULevelInstancePropertyOverrideContainer::UnregisterBaseContainerDelegates

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 63 · prototype

```
void ULevelInstancePropertyOverrideContainer::UnregisterBaseContainerDelegates()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362507)

<a id="sym-1362543"></a>

## ULevelInstancePropertyOverrideContainer::OnBaseContainerActorDescRemoved

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 65 · prototype

```
void ULevelInstancePropertyOverrideContainer::OnBaseContainerActorDescRemoved(FWorldPartitionActorDesc * InActorDesc)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362509)

<a id="sym-1362544"></a>

## ULevelInstancePropertyOverrideContainer::OnBaseContainerActorDescPreUpdate

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 66 · prototype

```
void ULevelInstancePropertyOverrideContainer::OnBaseContainerActorDescPreUpdate(FWorldPartitionActorDesc * InActorDesc)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362510)

<a id="sym-1362545"></a>

## ULevelInstancePropertyOverrideContainer::OnBaseContainerActorDescUpdating

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 67 · prototype

```
void ULevelInstancePropertyOverrideContainer::OnBaseContainerActorDescUpdating(FWorldPartitionActorDesc * InActorDesc)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362511)

<a id="sym-1362546"></a>

## ULevelInstancePropertyOverrideContainer::OnBaseContainerActorDescUpdated

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 68 · prototype

```
void ULevelInstancePropertyOverrideContainer::OnBaseContainerActorDescUpdated(FWorldPartitionActorDesc * InActorDesc)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362512)

<a id="sym-1362547"></a>

## ULevelInstancePropertyOverrideContainer::GetBaseContainer

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideContainer.h, строка 70 · prototype

```
UActorDescContainer * ULevelInstancePropertyOverrideContainer::GetBaseContainer() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362505)

<a id="sym-1362548"></a>

## FPropertyOverrideUtils::CopyFrom

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.cpp, строка 23 · function

```
void FPropertyOverrideUtils::CopyFrom(const FWorldPartitionActorDesc * InSource,FWorldPartitionActorDesc * InDestination)
```

AST · строки 23–29

```
25 Вызывает check(InSource->GetGuid() == InDestination->GetGuid())
26 Вызывает check(InSource->GetActorNativeClass() == InDestination->GetActorNativeClass())
27 Записывает в InDestination->ActorPackage значение InSource->GetActorPackage()
28 Записывает в InDestination->ActorPath значение InSource->GetActorSoftPath()
```

<a id="sym-1362549"></a>

## FPropertyOverrideUtils::Serialize

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.cpp, строка 31 · function

```
void FPropertyOverrideUtils::Serialize(FArchive & Ar,FWorldPartitionActorDesc * InActorDesc,const FWorldPartitionActorDesc * InBaseDesc)
```

AST · строки 31–40

```
33 Вызывает check(InActorDesc)
34 Вызывает check(InBaseDesc)
36 Объявляет — FActorDescArchive ActorDescAr(Ar, InActorDesc, InBaseDesc);
37 Вызывает ActorDescAr.Init()
39 Вызывает InActorDesc->Serialize(ActorDescAr)
```

<a id="sym-1362550"></a>

## FLevelInstancePropertyOverrideDesc::~FLevelInstancePropertyOverrideDesc

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.cpp, строка 43 · function

```
FLevelInstancePropertyOverrideDesc::~FLevelInstancePropertyOverrideDesc()
```

AST · строки 43–52

```
45 Вызывает ActorDescsPerContainer.Empty()
47 Если (BaseContainer && !IsEngineExitRequested())
49   Вызывает UActorDescContainerSubsystem::GetChecked().UnregisterContainer(BaseContainer)
51 Записывает в BaseContainer значение nullptr
```

<a id="sym-1362551"></a>

## FLevelInstancePropertyOverrideDesc::Init

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.cpp, строка 54 · function

```
void FLevelInstancePropertyOverrideDesc::Init(const ULevelInstancePropertyOverrideAsset * InPropertyOverride)
```

AST · строки 54–107

```
56 Вызывает check(!BaseContainer)
57 Записывает в AssetPath значение FSoftObjectPath(InPropertyOverride)
58 Записывает в PackageName значение InPropertyOverride->GetPackage()->GetFName()
59 Записывает в WorldAsset значение InPropertyOverride->GetWorldAsset().ToSoftObjectPath()
61 Объявляет — UActorDescContainer* BaseContainerPtr = UActorDescContainerSubsystem::GetChecked().RegisterContainer({ *WorldAsset.GetLongPackageName() });
62 Записывает в BaseContainer значение BaseContainerPtr
66 Если (InPropertyOverride->bSavingOverrideEdit)
68   Перебор — for (auto const& [ContainerPath, ContainerOverride] : InPropertyOverride->GetPropertyOverridesPerContainer())
70     Объявляет — TMap<FGuid, TSharedPtr<FWorldPartitionActorDesc>> SavedActorDescs;
72     Перебор — for (auto const& [ActorGuid, ActorOverride] : ContainerOverride.ActorOverrides)
77       Если (AActor* Actor = ActorOverride.Actor.Get(); IsValid(Actor) && Actor->IsPackageExternal())
79         Объявляет — ULevelStreaming* LevelStreaming = FLevelUtils::FindStreamingLevel(Actor->GetLevel());
80         Вызывает check(LevelStreaming)
83         Вызывает check(Actor->GetLevel()->bAlreadyMovedActors)
84         Вызывает FLevelUtils::RemoveEditorTransform(LevelStreaming, false, Actor)
86         Объявляет — TSharedPtr<FWorldPartitionActorDesc> NewActorDesc = MakeShareable(Actor->CreateActorDesc().Release());
88         Объявляет — const FWorldPartitionActorDesc* BaseDesc = GetBaseDescByGuid(ContainerPath, ActorGuid);
89         Вызывает check(BaseDesc)
92         Вызывает FPropertyOverrideUtils::CopyFrom(BaseDesc, NewActorDesc.Get())
95         Вызывает FLevelUtils::ApplyEditorTransform(LevelStreaming, false, Actor)
97         Вызывает SavedActorDescs.Add(NewActorDesc->GetGuid(), NewActorDesc)
101     Если (SavedActorDescs.Num() > 0)
103       Вызывает ActorDescsPerContainer.Add(ContainerPath, MoveTemp(SavedActorDescs))
```

<a id="sym-1362552"></a>

## FLevelInstancePropertyOverrideDesc::TransferNonEditedContainers

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.cpp, строка 109 · function

```
void FLevelInstancePropertyOverrideDesc::TransferNonEditedContainers(const FLevelInstancePropertyOverrideDesc * InExistingOverrideDesc)
```

AST · строки 109–129

```
111 Вызывает check(InExistingOverrideDesc->GetWorldPackage() == GetWorldPackage())
112 Перебор — for (auto const& [ContainerPath, ContainerOverride] : InExistingOverrideDesc->ActorDescsPerContainer)
115   Если (!ActorDescsPerContainer.Contains(ContainerPath))
117     Объявляет — TMap<FGuid, TSharedPtr<FWorldPartitionActorDesc>>& ActorDescs = ActorDescsPerContainer.Add(ContainerPath);
118     Перебор — for (auto const& [ActorGuid, ActorDesc] : ContainerOverride)
120       Если (!ActorDescs.Contains(ActorGuid))
122         Вызывает ActorDescs.Add(ActorGuid, ActorDesc)
124         Вызывает ActorDesc->SetContainer(nullptr)
```

<a id="sym-1362553"></a>

## FLevelInstancePropertyOverrideDesc::SetContainerForActorDescs

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.cpp, строка 131 · function

```
void FLevelInstancePropertyOverrideDesc::SetContainerForActorDescs(UActorDescContainer * InContainer)
```

AST · строки 131–146

```
133 Перебор — for (auto& [ContainerPath, ActorDescs] : ActorDescsPerContainer)
135   Перебор — for (auto& [ActorGuid, ActorDesc] : ActorDescs)
137     Объявляет — const UActorDescContainer* CurrentContainer = ActorDesc->GetContainer();
139     Вызывает check(!CurrentContainer || CurrentContainer == InContainer)
140     Если (!CurrentContainer)
142       Вызывает ActorDesc->SetContainer(InContainer)
```

<a id="sym-1362554"></a>

## FLevelInstancePropertyOverrideDesc::GetContainerName

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.cpp, строка 148 · function

```
FString FLevelInstancePropertyOverrideDesc::GetContainerName() const
```

Возвращает результат GetContainerNameFromAssetPath с аргументами AssetPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает GetContainerNameFromAssetPath(AssetPath)
```

<a id="sym-1362555"></a>

## FLevelInstancePropertyOverrideDesc::GetContainerNameFromAssetPath

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.cpp, строка 153 · function

```
FString FLevelInstancePropertyOverrideDesc::GetContainerNameFromAssetPath(const FSoftObjectPath & InAssetPath)
```

Возвращает результат InAssetPath.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает InAssetPath.ToString()
```

<a id="sym-1362556"></a>

## FLevelInstancePropertyOverrideDesc::GetContainerNameFromAsset

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.cpp, строка 158 · function

```
FString FLevelInstancePropertyOverrideDesc::GetContainerNameFromAsset(ULevelInstancePropertyOverrideAsset * InAsset)
```

AST · строки 158–161

```
160 Возвращает GetContainerNameFromAssetPath(FSoftObjectPath(InAsset))
```

<a id="sym-1362557"></a>

## FLevelInstancePropertyOverrideDesc::GetOverrideActorDesc

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.cpp, строка 163 · function

```
FWorldPartitionActorDesc * FLevelInstancePropertyOverrideDesc::GetOverrideActorDesc(const FGuid & InActorGuid,const FActorContainerPath & InContainerPath)
```

AST · строки 163–174

```
165 Если (const TMap<FGuid, TSharedPtr<FWorldPartitionActorDesc>>* ActorDescs = ActorDescsPerContainer.Find(InContainerPath))
167   Если (const TSharedPtr<FWorldPartitionActorDesc>* ActorDesc = ActorDescs->Find(InActorGuid))
169     Возвращает ActorDesc->Get()
173 Возвращает nullptr
```

<a id="sym-1362558"></a>

## FLevelInstancePropertyOverrideDesc::GetOverrideActorDesc

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.cpp, строка 176 · function

```
const FWorldPartitionActorDesc * FLevelInstancePropertyOverrideDesc::GetOverrideActorDesc(const FGuid & InActorGuid,const FActorContainerPath & InContainerPath) const
```

AST · строки 176–179

```
178 Возвращает const_cast<FLevelInstancePropertyOverrideDesc*>(this)->GetOverrideActorDesc(InActorGuid, InContainerPath)
```

<a id="sym-1362559"></a>

## FLevelInstancePropertyOverrideDesc::GetBaseContainer

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.cpp, строка 181 · function

```
const UActorDescContainer * FLevelInstancePropertyOverrideDesc::GetBaseContainer(const UActorDescContainer * InContainer,const FActorContainerPath & InContainerPath) const
```

AST · строки 181–202

```
183 Вызывает check(InContainer)
185 Объявляет — const UActorDescContainer* Container = InContainer;
186 Перебор — for (const FGuid& ContainerGuid : InContainerPath.ContainerGuids)
188   Объявляет — const FWorldPartitionActorDesc* ContainerDesc = Container->GetActorDesc(ContainerGuid);
189   Если (!ContainerDesc)
191     Возвращает nullptr
194   Записывает в Container значение ContainerDesc->GetChildContainer()
195   Если (!Container)
197     Возвращает nullptr
201 Возвращает Container
```

<a id="sym-1362560"></a>

## FLevelInstancePropertyOverrideDesc::GetBaseDescByGuid

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.cpp, строка 204 · function

```
const FWorldPartitionActorDesc * FLevelInstancePropertyOverrideDesc::GetBaseDescByGuid(const FActorContainerPath & InContainerPath,const FGuid & InActorGuid) const
```

AST · строки 204–214

```
206 Вызывает check(BaseContainer)
208 Если (const UActorDescContainer* Container = GetBaseContainer(BaseContainer, InContainerPath))
210   Возвращает Container->GetActorDesc(InActorGuid)
213 Возвращает nullptr
```

<a id="sym-1362561"></a>

## FLevelInstancePropertyOverrideDesc::SerializeTo

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.cpp, строка 216 · function

```
void FLevelInstancePropertyOverrideDesc::SerializeTo(TArray<uint8> & OutPayload)
```

AST · строки 216–261

```
218 Вызывает check(BaseContainer)
220 Объявляет — TArray<uint8> UnversionedPayloadData;
221 Объявляет — FMemoryWriter MemoryWriter(UnversionedPayloadData, true);
223 Объявляет — FString WorldAssetStr = WorldAsset.ToString();
224 Операция — MemoryWriter << WorldAssetStr
226 Объявляет — int32 ContainerCount = ActorDescsPerContainer.Num();
227 Операция — MemoryWriter << ContainerCount
230 Перебор — for (const auto& [ContainerPath, ActorDescs] : ActorDescsPerContainer)
233   Операция — MemoryWriter << const_cast<FActorContainerPath&>(ContainerPath)
235   Объявляет — int32 ActorDescCount = ActorDescs.Num();
236   Операция — MemoryWriter << ActorDescCount
238   Перебор — for (const auto& [ActorGuid, ActorDesc] : ActorDescs)
240     Объявляет — FGuid CopyGuid = ActorGuid;
241     Операция — MemoryWriter << CopyGuid
244     Объявляет — FString NativeClass = ActorDesc->GetNativeClass().ToString();
245     Операция — MemoryWriter << NativeClass
247     Объявляет — const FWorldPartitionActorDesc* BaseDesc = GetBaseDescByGuid(ContainerPath, ActorGuid);
248     Вызывает FPropertyOverrideUtils::Serialize(MemoryWriter, ActorDesc.Get(), BaseDesc)
253 Объявляет — TArray<uint8> HeaderData;
254 Объявляет — FMemoryWriter HeaderAr(HeaderData);
255 Объявляет — FCustomVersionContainer CustomVersions = MemoryWriter.GetCustomVersions();
256 Вызывает CustomVersions.Serialize(HeaderAr)
259 Записывает в OutPayload значение MoveTemp(HeaderData)
260 Вызывает OutPayload.Append(UnversionedPayloadData)
```

<a id="sym-1362562"></a>

## FLevelInstancePropertyOverrideDesc::SerializeFrom

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.cpp, строка 263 · function

```
void FLevelInstancePropertyOverrideDesc::SerializeFrom(const TArray<uint8> & InPayload)
```

AST · строки 263–326

```
266 Объявляет — FMemoryReader MemoryReader(InPayload, true);
269 Объявляет — FCustomVersionContainer CustomVersions;
270 Вызывает CustomVersions.Serialize(MemoryReader)
271 Вызывает MemoryReader.SetCustomVersions(CustomVersions)
273 Объявляет — FString WorldAssetStr;
274 Операция — MemoryReader << WorldAssetStr
275 Записывает в WorldAsset значение FSoftObjectPath(WorldAssetStr)
276 Вызывает UAssetRegistryHelpers::FixupRedirectedAssetPath(WorldAsset)
278 Вызывает check(!BaseContainer)
279 Записывает в BaseContainer значение UActorDescContainerSubsystem::GetChecked().RegisterContainer({ *WorldAsset.GetLongPackageName() })
281 Объявляет — int32 ContainerCount = 0;
282 Операция — MemoryReader << ContainerCount
284 Цикл — for (int32 i = 0; i < ContainerCount; ++i)
286   Объявляет — FActorContainerPath ContainerPath;
287   Операция — MemoryReader << ContainerPath
289   Объявляет — TMap<FGuid, TSharedPtr<FWorldPartitionActorDesc>>& ActorDescs = ActorDescsPerContainer.Add(ContainerPath);
291   Объявляет — int32 ActorDescCount = 0;
292   Операция — MemoryReader << ActorDescCount
294   Цикл — for (int32 j = 0; j < ActorDescCount; ++j)
296     Объявляет — FGuid ActorGuid;
297     Операция — MemoryReader << ActorGuid
299     Объявляет — FString NativeClass;
300     Операция — MemoryReader << NativeClass
302     Объявляет — UClass* NativeClassPtr = FWorldPartitionActorDescUtils::GetActorNativeClassFromString(NativeClass);
304     Объявляет — const FWorldPartitionActorDesc* BaseDesc = GetBaseDescByGuid(ContainerPath, ActorGuid);
306     Объявляет — const bool bValidOverride = BaseDesc && BaseDesc->GetActorNativeClass() == NativeClassPtr;
308     Объявляет — TSharedPtr<FWorldPartitionActorDesc> NewActorDesc = MakeShareable(AActor::StaticCreateClassActorDesc(NativeClassPtr ? NativeClassPtr : AActor::StaticClass()).Release());
309     Объявляет — FActorDescArchive ActorDescArchive(MemoryReader, NewActorDesc.Get(), bValidOverride ? BaseDesc : nullptr);
310     Вызывает ActorDescArchive.Init()
312     Объявляет — FWorldPartitionActorDescInitData ActorDescInitData = FWorldPartitionActorDescInitData(&ActorDescArchive) .SetNativeClass(NativeClassPtr);
314     Если (bValidOverride)
316       Вызывает ActorDescInitData.SetPackageName(BaseDesc->GetActorPackage()).SetActorPath(BaseDesc->GetActorSoftPath())
318     Вызывает NewActorDesc->Init(ActorDescInitData)
320     Если (bValidOverride)
322       Вызывает ActorDescs.Add(NewActorDesc->GetGuid(), NewActorDesc)
```

<a id="sym-1362563"></a>

## operator <<

Source/Runtime/Engine/Private/WorldPartition/LevelInstance/LevelInstancePropertyOverrideDesc.cpp, строка 328 · function

```
FArchive & operator <<(FArchive & Ar,FLevelInstancePropertyOverrideDesc & InPropertyOverrideDesc)
```

Границы Ctags · строки 328–354

```
330 Объявляет — int32 PayloadSize = 0;
331 Объявляет — TArray<uint8> Payload;
333 Если (Ar.IsSaving())
335   Вызывает InPropertyOverrideDesc.SerializeTo(Payload)
336   Записывает в PayloadSize значение Payload.Num()
339 Операция — Ar << PayloadSize
341 Если (Ar.IsLoading())
343   Вызывает Payload.SetNumUninitialized(PayloadSize)
346 Вызывает Ar.Serialize(Payload.GetData(), PayloadSize)
348 Если (Ar.IsLoading())
350   Вызывает InPropertyOverrideDesc.SerializeFrom(Payload)
353 Возвращает Ar
```

<a id="sym-1362564"></a>

## FLoaderAdapterActor::FLoaderAdapterActor

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterActor.cpp, строка 7 · function

```
FLoaderAdapterActor::FLoaderAdapterActor(AActor * InActor)
```

AST · строки 7–12

```
8 Инициализирует — : ILoaderAdapterSpatial(InActor->GetWorld()) , Actor(InActor)
11 Вызывает SetUserCreated(true)
```

<a id="sym-1362565"></a>

## FLoaderAdapterActor::GetBoundingBox

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterActor.cpp, строка 14 · function

```
TOptional<FBox> FLoaderAdapterActor::GetBoundingBox() const
```

Возвращает результат Actor->GetComponentsBoundingBox с аргументами /*bNonColliding*/true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает Actor->GetComponentsBoundingBox(/*bNonColliding*/true)
```

<a id="sym-1362566"></a>

## FLoaderAdapterActor::GetLabel

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterActor.cpp, строка 19 · function

```
TOptional<FString> FLoaderAdapterActor::GetLabel() const
```

Возвращает результат Actor->GetActorNameOrLabel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает Actor->GetActorNameOrLabel()
```

<a id="sym-1362567"></a>

## FLoaderAdapterActor::Intersect

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterActor.cpp, строка 24 · function

```
bool FLoaderAdapterActor::Intersect(const FBox & Box) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–28

```
27 Возвращает true
```

<a id="sym-1362568"></a>

## FLoaderAdapterActorList::FLoaderAdapterActorList

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterActorList.cpp, строка 10 · function

```
FLoaderAdapterActorList::FLoaderAdapterActorList(UWorld * InWorld)
```

AST · строки 10–14

```
11 Инициализирует — : FLoaderAdapterList(InWorld)
13 Вызывает Load()
```

<a id="sym-1362569"></a>

## FLoaderAdapterActorList::AddActors

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterActorList.cpp, строка 16 · function

```
void FLoaderAdapterActorList::AddActors(const TArray<FGuid> & ActorGuids)
```

AST · строки 16–34

```
18 Если (UWorldPartition* WorldPartition = GetWorld()->GetWorldPartition())
20   Объявляет — TArray<FWorldPartitionHandle> ActorHandles;
21   Вызывает ActorHandles.Reserve(ActorGuids.Num())
23   Перебор — for (const FGuid& ActorGuid : ActorGuids)
25     Объявляет — FWorldPartitionHandle ActorHandle(WorldPartition, ActorGuid);
26     Если (ActorHandle.IsValid())
28       Вызывает ActorHandles.Add(ActorHandle)
32   Вызывает AddActors(ActorHandles)
```

<a id="sym-1362570"></a>

## FLoaderAdapterActorList::AddActors

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterActorList.cpp, строка 36 · function

```
void FLoaderAdapterActorList::AddActors(const TArray<FWorldPartitionHandle> & ActorHandles)
```

AST · строки 36–40

```
38 Вызывает Actors.Append(ActorHandles)
39 Вызывает RefreshLoadedState()
```

<a id="sym-1362571"></a>

## FLoaderAdapterActorList::RemoveActors

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterActorList.cpp, строка 42 · function

```
void FLoaderAdapterActorList::RemoveActors(const TArray<FGuid> & ActorGuids)
```

AST · строки 42–60

```
44 Если (UWorldPartition* WorldPartition = GetWorld()->GetWorldPartition())
46   Объявляет — TArray<FWorldPartitionHandle> ActorHandles;
47   Вызывает ActorHandles.Reserve(ActorGuids.Num())
49   Перебор — for (const FGuid& ActorGuid : ActorGuids)
51     Объявляет — FWorldPartitionHandle ActorHandle(WorldPartition, ActorGuid);
52     Если (ActorHandle.IsValid())
54       Вызывает ActorHandles.Add(ActorHandle)
58   Вызывает RemoveActors(ActorHandles)
```

<a id="sym-1362572"></a>

## FLoaderAdapterActorList::RemoveActors

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterActorList.cpp, строка 62 · function

```
void FLoaderAdapterActorList::RemoveActors(const TArray<FWorldPartitionHandle> & ActorHandles)
```

AST · строки 62–84

```
64 Записывает в ActorsToRemove значение TSet<FWorldPartitionHandle>(ActorHandles)
66 Перебор — for (const FWorldPartitionHandle& ActorHandle : ActorHandles)
68   Если (ActorHandle->IsChildContainerInstance())
70     Если (UWorldPartition* ContainerWorldPartition = GetLoadedChildWorldPartition(ActorHandle); ContainerWorldPartition && ContainerWorldPartition->IsStreamingEnabledInEditor())
72       Цикл — for (FActorDescContainerInstanceCollection::TIterator<> Iterator(ContainerWorldPartition); Iterator; ++Iterator)
74         Объявляет — FWorldPartitionHandle SubActorHandle(ContainerWorldPartition, Iterator->GetGuid());
75         Вызывает ActorsToRemove.Add(SubActorHandle)
81 Вызывает RefreshLoadedState()
82 Записывает в Actors значение Actors.Difference(ActorsToRemove)
83 Вызывает ActorsToRemove.Empty()
```

<a id="sym-1362573"></a>

## FLoaderAdapterActorList::ContainsActor

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterActorList.cpp, строка 86 · function

```
bool FLoaderAdapterActorList::ContainsActor(const FGuid & ActorGuid) const
```

AST · строки 86–97

```
88 Если (UWorldPartition* WorldPartition = GetWorld()->GetWorldPartition())
90   Объявляет — FWorldPartitionHandle ActorHandle(WorldPartition, ActorGuid);
91   Если (ActorHandle.IsValid())
93     Возвращает ContainsActor(ActorHandle)
96 Возвращает false
```

<a id="sym-1362574"></a>

## FLoaderAdapterActorList::ContainsActor

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterActorList.cpp, строка 99 · function

```
bool FLoaderAdapterActorList::ContainsActor(const FWorldPartitionHandle & ActorHandle) const
```

Возвращает результат Actors.Contains с аргументами ActorHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает Actors.Contains(ActorHandle)
```

<a id="sym-1362575"></a>

## FLoaderAdapterActorList::PassActorDescFilter

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterActorList.cpp, строка 104 · function

```
bool FLoaderAdapterActorList::PassActorDescFilter(const FWorldPartitionHandle & ActorHandle) const
```

AST · строки 104–107

```
106 Возвращает ActorHandle.IsValid() && !ActorsToRemove.Contains(ActorHandle) && FLoaderAdapterList::PassActorDescFilter(ActorHandle)
```

<a id="sym-1362576"></a>

## FLoaderAdapterList::FLoaderAdapterList

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterList.cpp, строка 11 · function

```
FLoaderAdapterList::FLoaderAdapterList(UWorld * InWorld)
```

AST · строки 11–13

```
12 Инициализирует — : ILoaderAdapter(InWorld)
13 Пустое тело функции.
```

<a id="sym-1362577"></a>

## FLoaderAdapterList::ForEachActor

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterList.cpp, строка 15 · function

```
void FLoaderAdapterList::ForEachActor(TFunctionRef<void (const FWorldPartitionHandle &)> InOperation) const
```

AST · строки 15–25

```
17 Перебор — for (const FWorldPartitionHandle& Actor : Actors)
19   Если (Actor.IsValid())
21     Вызывает InOperation(Actor)
22     Вызывает HandleActorContainer(Actor, InOperation)
```

<a id="sym-1362578"></a>

## FLoaderAdapterList::HandleActorContainer

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterList.cpp, строка 27 · function

```
void FLoaderAdapterList::HandleActorContainer(const FWorldPartitionHandle & InActor,TFunctionRef<void (const FWorldPartitionHandle &)> InOperation) const
```

AST · строки 27–41

```
29 Если (InActor->IsChildContainerInstance())
31   Если (UWorldPartition* ContainerWorldPartition = GetLoadedChildWorldPartition(InActor); ContainerWorldPartition && ContainerWorldPartition->IsStreamingEnabledInEditor())
33     Цикл — for (FActorDescContainerInstanceCollection::TIterator<> Iterator(ContainerWorldPartition); Iterator; ++Iterator)
35       Объявляет — FWorldPartitionHandle ActorHandle(ContainerWorldPartition, Iterator->GetGuid());
36       Вызывает InOperation(ActorHandle)
37       Вызывает HandleActorContainer(ActorHandle, InOperation)
```

<a id="sym-1362579"></a>

## LoaderAdapterPinnedActorsUtils::SupportsPinning

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterPinnedActors.cpp, строка 16 · function

```
bool LoaderAdapterPinnedActorsUtils::SupportsPinning(FWorldPartitionActorDescInstance * InActorDescInstance,bool bCheckIsMainWorldPartition)
```

AST · строки 16–42

```
18 Если (!InActorDescInstance)
20   Возвращает false
24 Если (!InActorDescInstance->GetIsSpatiallyLoaded() && !InActorDescInstance->GetActorIsRuntimeOnly())
26   Возвращает false
30 Если (!InActorDescInstance->IsEditorRelevant() && !InActorDescInstance->GetActorIsRuntimeOnly())
32   Возвращает false
35 Если (UActorDescContainerInstance* ContainerInstance = InActorDescInstance->GetContainerInstance())
37   Объявляет — const UWorldPartition* ContainerWorldPartition = ContainerInstance->GetOuterWorldPartition();
38   Возвращает ContainerWorldPartition && (ContainerWorldPartition->IsMainWorldPartition() || !bCheckIsMainWorldPartition)
41 Возвращает false
```

<a id="sym-1362580"></a>

## FLoaderAdapterPinnedActors::PassActorDescFilter

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterPinnedActors.cpp, строка 45 · function

```
bool FLoaderAdapterPinnedActors::PassActorDescFilter(const FWorldPartitionHandle & ActorHandle) const
```

AST · строки 45–51

```
49 Объявляет — const bool bCheckIsMainWorldPartition = false;
50 Возвращает ActorHandle.IsValid() && !ActorsToRemove.Contains(ActorHandle) && LoaderAdapterPinnedActorsUtils::SupportsPinning(*ActorHandle, bCheckIsMainWorldPartition)
```

<a id="sym-1362581"></a>

## FLoaderAdapterPinnedActors::SupportsPinning

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterPinnedActors.cpp, строка 53 · function

```
bool FLoaderAdapterPinnedActors::SupportsPinning(FWorldPartitionActorDescInstance * InActorDescInstance)
```

AST · строки 53–58

```
56 Объявляет — const bool bCheckIsMainWorldPartition = true;
57 Возвращает LoaderAdapterPinnedActorsUtils::SupportsPinning(InActorDescInstance, bCheckIsMainWorldPartition)
```

<a id="sym-1362582"></a>

## FLoaderAdapterPinnedActors::SupportsPinning

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterPinnedActors.cpp, строка 60 · function

```
bool FLoaderAdapterPinnedActors::SupportsPinning(AActor * InActor)
```

AST · строки 60–73

```
62 Если (InActor)
65   Объявляет — const ULevel* Level = InActor->GetLevel();
66   Объявляет — const UWorld* World = Level->GetWorld();
69   Возвращает World && !World->IsGameWorld() && !!World->GetWorldPartition() && Level->IsPersistentLevel() && InActor->IsPackageExternal() && (InActor->GetIsSpatiallyLoaded() || InActor->IsRuntimeOnly())
72 Возвращает false
```

<a id="sym-1362583"></a>

## FLoaderAdapterShape::FLoaderAdapterShape

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterShape.cpp, строка 6 · function

```
FLoaderAdapterShape::FLoaderAdapterShape(UWorld * InWorld,const FBox & InBoundingBox,const FString & InLabel)
```

AST · строки 6–12

```
7 Инициализирует — : ILoaderAdapterSpatial(InWorld) , BoundingBox(InBoundingBox) , Label(InLabel)
11 Вызывает ensureMsgf(BoundingBox.IsValid, TEXT("Invalid FLoaderAdapterShape: %s"), *InLabel)
```

<a id="sym-1362584"></a>

## FLoaderAdapterShape::GetBoundingBox

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterShape.cpp, строка 14 · function

```
TOptional<FBox> FLoaderAdapterShape::GetBoundingBox() const
```

AST · строки 14–17

```
16 Возвращает BoundingBox.IsValid? BoundingBox : TOptional<FBox>()
```

<a id="sym-1362585"></a>

## FLoaderAdapterShape::GetLabel

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterShape.cpp, строка 19 · function

```
TOptional<FString> FLoaderAdapterShape::GetLabel() const
```

AST · строки 19–22

```
21 Возвращает Label
```

<a id="sym-1362586"></a>

## FLoaderAdapterShape::Intersect

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterShape.cpp, строка 24 · function

```
bool FLoaderAdapterShape::Intersect(const FBox & Box) const
```

Возвращает результат BoundingBox.Intersect с аргументами Box. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает BoundingBox.Intersect(Box)
```

<a id="sym-1362587"></a>

## ILoaderAdapterSpatial::ILoaderAdapterSpatial

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterSpatial.cpp, строка 11 · function

```
ILoaderAdapterSpatial::ILoaderAdapterSpatial(UWorld * InWorld)
```

AST · строки 11–15

```
12 Инициализирует — : ILoaderAdapter(InWorld) , bIncludeSpatiallyLoadedActors(true) , bIncludeNonSpatiallyLoadedActors(false)
15 Пустое тело функции.
```

<a id="sym-1362588"></a>

## ILoaderAdapterSpatial::ForEachActor

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterSpatial.cpp, строка 17 · function

```
void ILoaderAdapterSpatial::ForEachActor(TFunctionRef<void (const FWorldPartitionHandle &)> InOperation) const
```

AST · строки 17–26

```
19 Если (GetBoundingBox().IsSet())
21   Если (UWorldPartition* WorldPartition = GetWorld()->GetWorldPartition())
23     Вызывает HandleIntersectingContainer(WorldPartition, *GetBoundingBox(), InOperation)
```

<a id="sym-1362589"></a>

## ILoaderAdapterSpatial::HandleIntersectingContainer

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterSpatial.cpp, строка 28 · function

```
void ILoaderAdapterSpatial::HandleIntersectingContainer(UWorldPartition * InWorldPartition,const FBox & InBoundingBox,TFunctionRef<void (const FWorldPartitionHandle &)> InOperation) const
```

AST · строки 28–54

```
30 Объявляет — UWorldPartitionEditorHash::FForEachIntersectingActorParams ForEachIntersectingActorParams = UWorldPartitionEditorHash::FForEachIntersectingActorParams() .SetIncludeSpatiallyLoadedActors(bIncludeSpatiallyLoadedActors) .SetIncludeNonSpatiallyLoadedActors(bIncludeNonSpatiallyLoadedActors);
34 Объявляет — const FTransform InstanceTransform = InWorldPartition->GetInstanceTransform();
35 Объявляет — const FBox LocalBoundingBox = InBoundingBox.InverseTransformBy(InstanceTransform);
36 Вызывает InWorldPartition->EditorHash->ForEachIntersectingActor(LocalBoundingBox, [this, InWorldPartition, &InstanceTransform, &InOperation](FWorldPartitionActorDescInstance* ActorDescInstance) { const FBox WorldActorEditorBounds = ActorDescInstance->GetLocalEditorBounds().TransformBy(InstanceTransform); if (Intersect(WorldActorEditorBounds)) { FWorldPartitionHandle ActorHandle(InWorldPartition, ActorDescInstance->GetGuid()); InOperation(ActorHandle); if (ActorDescInstance->GetIsSpatiallyLoaded() && ActorDescInstance->IsChildContainerInstance()) { if (UWorldPartition* ContainerWorldPartition = GetLoadedChildWorldPartition(ActorHandle)) { const FBox InnerBoundingBox = ContainerWorldPartition->IsStreamingEnabledInEditor() ? *GetBoundingBox() : FBox(FVector(-HALF_WORLD_MAX), FVector(HALF_WORLD_MAX)); HandleIntersectingContainer(ContainerWorldPartition, InnerBoundingBox, InOperation); } } } }, ForEachIntersectingActorParams)
```

<a id="sym-1362590"></a>

## ILoaderAdapterSpatial::HandleIntersectingContainer::__anon257117b60102

Source/Runtime/Engine/Private/WorldPartition/LoaderAdapter/LoaderAdapterSpatial.cpp, строка 37 · function

```
ILoaderAdapterSpatial::HandleIntersectingContainer::__anon257117b60102(FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 37–53

```
36 Захват лямбды — [this, InWorldPartition, &InstanceTransform, &InOperation]
38 Объявляет — const FBox WorldActorEditorBounds = ActorDescInstance->GetLocalEditorBounds().TransformBy(InstanceTransform);
39 Если (Intersect(WorldActorEditorBounds))
41   Объявляет — FWorldPartitionHandle ActorHandle(InWorldPartition, ActorDescInstance->GetGuid());
42   Вызывает InOperation(ActorHandle)
44   Если (ActorDescInstance->GetIsSpatiallyLoaded() && ActorDescInstance->IsChildContainerInstance())
46     Если (UWorldPartition* ContainerWorldPartition = GetLoadedChildWorldPartition(ActorHandle))
48       Объявляет — const FBox InnerBoundingBox = ContainerWorldPartition->IsStreamingEnabledInEditor() ? *GetBoundingBox() : FBox(FVector(-HALF_WORLD_MAX), FVector(HALF_WORLD_MAX));
49       Вызывает HandleIntersectingContainer(ContainerWorldPartition, InnerBoundingBox, InOperation)
```

<a id="sym-1362591"></a>

## ANavigationDataChunkActor::ANavigationDataChunkActor

Source/Runtime/Engine/Private/WorldPartition/NavigationData/NavigationDataChunkActor.cpp, строка 13 · function

```
ANavigationDataChunkActor::ANavigationDataChunkActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–18

```
14 Инициализирует — : Super(ObjectInitializer)
16 Вызывает SetCanBeDamaged(false)
17 Вызывает SetActorEnableCollision(false)
```

<a id="sym-1362592"></a>

## ANavigationDataChunkActor::PostLoad

Source/Runtime/Engine/Private/WorldPartition/NavigationData/NavigationDataChunkActor.cpp, строка 21 · function

```
void ANavigationDataChunkActor::PostLoad()
```

AST · строки 21–39

```
23 Вызывает Super::PostLoad()
25 Если (UWorld* World = GetWorld())
27   Если (UNavigationSystemBase* NavSys = World->GetNavigationSystem())
29     Если (NavSys->IsWorldInitDone())
31       Вызывает AddNavigationDataChunkInEditor(*NavSys)
33     Иначе
35       Вызывает UNavigationSystemBase::OnNavigationInitDoneStaticDelegate().AddUObject(this, &ANavigationDataChunkActor::AddNavigationDataChunkInEditor)
```

<a id="sym-1362593"></a>

## ANavigationDataChunkActor::BeginDestroy

Source/Runtime/Engine/Private/WorldPartition/NavigationData/NavigationDataChunkActor.cpp, строка 41 · function

```
void ANavigationDataChunkActor::BeginDestroy()
```

AST · строки 41–56

```
43 Вызывает UNavigationSystemBase::OnNavigationInitDoneStaticDelegate().RemoveAll(this)
45 Если (GEditor)
47   Объявляет — const bool bIsInPIE = (GEditor->PlayWorld != nullptr) && (!GEditor->bIsSimulatingInEditor);
48   Если (!bIsInPIE)
50     Вызывает Log(ANSI_TO_TCHAR(__FUNCTION__))
51     Вызывает RemoveNavigationDataChunkFromWorld()
55 Вызывает Super::BeginDestroy()
```

<a id="sym-1362594"></a>

## ANavigationDataChunkActor::GetDefaultGridSize

Source/Runtime/Engine/Private/WorldPartition/NavigationData/NavigationDataChunkActor.cpp, строка 58 · function

```
uint32 ANavigationDataChunkActor::GetDefaultGridSize(UWorld * InWorld) const
```

AST · строки 58–61

```
60 Возвращает InWorld->GetWorldSettings()->NavigationDataChunkGridSize
```

<a id="sym-1362595"></a>

## ANavigationDataChunkActor::AddNavigationDataChunkInEditor

Source/Runtime/Engine/Private/WorldPartition/NavigationData/NavigationDataChunkActor.cpp, строка 63 · function

```
void ANavigationDataChunkActor::AddNavigationDataChunkInEditor(const UNavigationSystemBase & NavSys)
```

AST · строки 63–78

```
65 Если (GEditor)
67   Объявляет — const bool bIsInPIE = (GEditor->PlayWorld != nullptr) && (!GEditor->bIsSimulatingInEditor);
68   Если (!bIsInPIE)
70     Если (NavSys.GetWorld() == GetWorld())
72       Вызывает Log(ANSI_TO_TCHAR(__FUNCTION__))
73       Вызывает UE_LOGF(LogNavigation, Verbose, "   pos: %ls ext: %ls", *DataChunkActorBounds.GetCenter().ToCompactString(), *DataChunkActorBounds.GetExtent().ToCompactString())
74       Вызывает AddNavigationDataChunkToWorld()
```

<a id="sym-1362596"></a>

## ANavigationDataChunkActor::CollectNavData

Source/Runtime/Engine/Private/WorldPartition/NavigationData/NavigationDataChunkActor.cpp, строка 81 · function

```
void ANavigationDataChunkActor::CollectNavData(const FBox & QueryBounds,FBox & OutTilesBounds)
```

AST · строки 81–93

```
83 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ANavigationDataChunkActor::CollectNavData)
84 Вызывает Log(ANSI_TO_TCHAR(__FUNCTION__))
86 Если (UWorld* World = GetWorld())
88   Если (UNavigationSystemBase* NavSys = World->GetNavigationSystem())
90     Вызывает NavSys->FillNavigationDataChunkActor(QueryBounds, *this, OutTilesBounds)
```

<a id="sym-1362597"></a>

## ANavigationDataChunkActor::SetDataChunkActorBounds

Source/Runtime/Engine/Private/WorldPartition/NavigationData/NavigationDataChunkActor.cpp, строка 96 · function

```
void ANavigationDataChunkActor::SetDataChunkActorBounds(const FBox & InBounds)
```

Выполняет присваивание DataChunkActorBounds из InBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–99

```
98 Записывает в DataChunkActorBounds значение InBounds
```

<a id="sym-1362598"></a>

## ANavigationDataChunkActor::BeginPlay

Source/Runtime/Engine/Private/WorldPartition/NavigationData/NavigationDataChunkActor.cpp, строка 102 · function

```
void ANavigationDataChunkActor::BeginPlay()
```

AST · строки 102–107

```
104 Вызывает Log(ANSI_TO_TCHAR(__FUNCTION__))
105 Вызывает Super::BeginPlay()
106 Вызывает AddNavigationDataChunkToWorld()
```

<a id="sym-1362599"></a>

## ANavigationDataChunkActor::EndPlay

Source/Runtime/Engine/Private/WorldPartition/NavigationData/NavigationDataChunkActor.cpp, строка 109 · function

```
void ANavigationDataChunkActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 109–114

```
111 Вызывает Log(ANSI_TO_TCHAR(__FUNCTION__))
112 Вызывает RemoveNavigationDataChunkFromWorld()
113 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-1362600"></a>

## ANavigationDataChunkActor::AddNavigationDataChunkToWorld

Source/Runtime/Engine/Private/WorldPartition/NavigationData/NavigationDataChunkActor.cpp, строка 116 · function

```
void ANavigationDataChunkActor::AddNavigationDataChunkToWorld()
```

AST · строки 116–125

```
118 Если (UWorld* World = GetWorld())
120   Если (UNavigationSystemBase* NavSys = World->GetNavigationSystem())
122     Вызывает NavSys->AddNavigationDataChunk(*this)
```

<a id="sym-1362601"></a>

## ANavigationDataChunkActor::RemoveNavigationDataChunkFromWorld

Source/Runtime/Engine/Private/WorldPartition/NavigationData/NavigationDataChunkActor.cpp, строка 127 · function

```
void ANavigationDataChunkActor::RemoveNavigationDataChunkFromWorld()
```

AST · строки 127–136

```
129 Если (UWorld* World = GetWorld())
131   Если (UNavigationSystemBase* NavSys = World->GetNavigationSystem())
133     Вызывает NavSys->RemoveNavigationDataChunk(*this)
```

<a id="sym-1362602"></a>

## ANavigationDataChunkActor::Log

Source/Runtime/Engine/Private/WorldPartition/NavigationData/NavigationDataChunkActor.cpp, строка 138 · function

```
void ANavigationDataChunkActor::Log(const TCHAR * FunctionName) const
```

AST · строки 138–141

```
140 Вызывает UE_LOGF(LogNavigation, Verbose, "[%ls] %ls", *GetName(), FunctionName)
```

<a id="sym-1362603"></a>

## ANavigationDataChunkActor::GetActorBounds

Source/Runtime/Engine/Private/WorldPartition/NavigationData/NavigationDataChunkActor.cpp, строка 143 · function

```
void ANavigationDataChunkActor::GetActorBounds(bool bOnlyCollidingComponents,FVector & OutOrigin,FVector & OutBoxExtent,bool bIncludeFromChildActors) const
```

Передаёт управление DataChunkActorBounds.GetCenterAndExtents с аргументами OutOrigin, OutBoxExtent. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает DataChunkActorBounds.GetCenterAndExtents(OutOrigin, OutBoxExtent)
```

<a id="sym-1362604"></a>

## ANavigationDataChunkActor::GetStreamingBounds

Source/Runtime/Engine/Private/WorldPartition/NavigationData/NavigationDataChunkActor.cpp, строка 149 · function

```
void ANavigationDataChunkActor::GetStreamingBounds(FBox & OutRuntimeBounds,FBox & OutEditorBounds) const
```

AST · строки 149–152

```
151 Записывает в OutRuntimeBounds значение OutEditorBounds = DataChunkActorBounds
```

<a id="sym-1362605"></a>

## FPackedLevelActorDesc::Init

Source/Runtime/Engine/Private/WorldPartition/PackedLevelActor/PackedLevelActorDesc.cpp, строка 10 · function

```
void FPackedLevelActorDesc::Init(const AActor * InActor)
```

AST · строки 10–17

```
12 Вызывает FWorldPartitionActorDesc::Init(InActor)
14 Объявляет — const APackedLevelActor* PackedLevelActor = CastChecked<APackedLevelActor>(InActor);
15 Записывает в WorldAsset значение PackedLevelActor->GetWorldAsset().ToSoftObjectPath()
16 Записывает в ContainerFilter значение PackedLevelActor->GetFilter()
```

<a id="sym-1362606"></a>

## FPackedLevelActorDesc::Init

Source/Runtime/Engine/Private/WorldPartition/PackedLevelActor/PackedLevelActorDesc.cpp, строка 19 · function

```
void FPackedLevelActorDesc::Init(const FWorldPartitionActorDescInitData & DescData)
```

Передаёт управление FWorldPartitionActorDesc::Init с аргументами DescData. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает FWorldPartitionActorDesc::Init(DescData)
```

<a id="sym-1362607"></a>

## FPackedLevelActorDesc::Equals

Source/Runtime/Engine/Private/WorldPartition/PackedLevelActor/PackedLevelActorDesc.cpp, строка 24 · function

```
bool FPackedLevelActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

AST · строки 24–35

```
26 Если (FWorldPartitionActorDesc::Equals(Other))
28   Объявляет — const FPackedLevelActorDesc* PackedLevelActorDesc = (FPackedLevelActorDesc*)Other;
30   Возвращает WorldAsset == PackedLevelActorDesc->WorldAsset && ContainerFilter == PackedLevelActorDesc->ContainerFilter
34 Возвращает false
```

<a id="sym-1362608"></a>

## FPackedLevelActorDesc::Serialize

Source/Runtime/Engine/Private/WorldPartition/PackedLevelActor/PackedLevelActorDesc.cpp, строка 37 · function

```
void FPackedLevelActorDesc::Serialize(FArchive & Ar)
```

AST · строки 37–48

```
39 Вызывает FWorldPartitionActorDesc::Serialize(Ar)
41 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
43 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::PackedLevelActorDesc)
45   Операция — Ar << TDeltaSerialize<FSoftObjectPath>(WorldAsset)
46   Операция — Ar << TDeltaSerialize<FWorldPartitionActorFilter>(ContainerFilter)
```

<a id="sym-1362609"></a>

## URuntimePartition::URuntimePartition

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartition.cpp, строка 9 · function

```
URuntimePartition::URuntimePartition(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–18

```
10 Инициализирует — : Super(ObjectInitializer)
12 Ветка препроцессора — #if WITH_EDITOR
13   Вызывает SetDefaultValues()
16   Записывает в BoundsMethod значение ERuntimePartitionCellBoundsMethod::UseMinContentCellBounds
```

<a id="sym-1362610"></a>

## URuntimePartition::SetDefaultValues

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartition.cpp, строка 21 · function

```
void URuntimePartition::SetDefaultValues()
```

AST · строки 21–30

```
23 Записывает в bBlockOnSlowStreaming значение false
24 Записывает в bClientOnlyVisible значение false
25 Записывает в Priority значение 0
26 Записывает в BoundsMethod значение ERuntimePartitionCellBoundsMethod::UseContent
27 Записывает в LoadingRange значение 25600
28 Записывает в DebugColor значение FLinearColor::MakeRandomSeededColor(GetTypeHash(GetName()))
29 Записывает в HLODIndex значение INDEX_NONE
```

<a id="sym-1362611"></a>

## URuntimePartition::InitHLODRuntimePartitionFrom

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartition.cpp, строка 32 · function

```
void URuntimePartition::InitHLODRuntimePartitionFrom(const URuntimePartition * InRuntimePartition,int32 InHLODIndex)
```

AST · строки 32–36

```
34 Записывает в LoadingRange значение InRuntimePartition->LoadingRange * 2
35 Записывает в HLODIndex значение InHLODIndex
```

<a id="sym-1362612"></a>

## URuntimePartition::PostEditChangeProperty

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartition.cpp, строка 38 · function

```
void URuntimePartition::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 38–48

```
40 Объявляет — const FName PropertyName = InPropertyChangedEvent.GetPropertyName();
42 Если (PropertyName == GET_MEMBER_NAME_CHECKED(URuntimePartition, LoadingRange))
44   Записывает в LoadingRange значение FMath::Max(LoadingRange, 0)
47 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
```

<a id="sym-1362613"></a>

## URuntimePartition::CreateHLODRuntimePartition

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartition.cpp, строка 50 · function

```
URuntimePartition * URuntimePartition::CreateHLODRuntimePartition(int32 InHLODIndex) const
```

AST · строки 50–55

```
52 Объявляет — URuntimePartition* HLODRuntimePartition = DuplicateObject<URuntimePartition>(this, GetOuter());
53 Вызывает HLODRuntimePartition->InitHLODRuntimePartitionFrom(this, InHLODIndex)
54 Возвращает HLODRuntimePartition
```

<a id="sym-1362614"></a>

## URuntimePartition::CreateCellDesc

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartition.cpp, строка 57 · function

```
URuntimePartition::FCellDesc URuntimePartition::CreateCellDesc(const FString & InName,bool bInIsSpatiallyLoaded,int32 InLevel,const TArray<const IStreamingGenerationContext::FActorSetInstance * > & InActorSetInstances)
```

AST · строки 57–81

```
59 Объявляет — FCellDesc CellDesc;
62 Объявляет — TStringBuilder<512> StringBuilder;
63 Обновляет StringBuilder операцией += с Name.ToString()
64 Обновляет StringBuilder операцией += с TEXT("_")
65 Обновляет StringBuilder операцией += с InName
66 Записывает в CellDesc.Name значение *StringBuilder
69 Записывает в CellDesc.bBlockOnSlowStreaming значение bBlockOnSlowStreaming
70 Записывает в CellDesc.bClientOnlyVisible значение bClientOnlyVisible
71 Записывает в CellDesc.Priority значение Priority
74 Записывает в CellDesc.bIsSpatiallyLoaded значение bInIsSpatiallyLoaded
75 Записывает в CellDesc.Level значение InLevel
78 Записывает в CellDesc.ActorSetInstances значение InActorSetInstances
80 Возвращает CellDesc
```

<a id="sym-1362615"></a>

## URuntimePartition::FCellDescInstance::FCellDescInstance

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartition.cpp, строка 83 · function

```
URuntimePartition::FCellDescInstance::FCellDescInstance(const FCellDesc & InCellDesc,URuntimePartition * InSourcePartition,const TArray<const UDataLayerInstance * > & InDataLayerInstances,const FGuid & InContentBundleID)
```

Границы Ctags · строки 83–90

```
89 Записывает в bClientOnlyVisible значение InCellDesc.bClientOnlyVisible || FDataLayerUtils::IsClientOnlyFromDataLayers(DataLayerInstances)
```

<a id="sym-1362616"></a>

## FCellCoord::FCellCoord

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.cpp, строка 12 · function

```
FCellCoord::FCellCoord(int64 InX,int64 InY,int64 InZ,int32 InLevel)
```

AST · строки 12–17

```
13 Инициализирует — : X(InX) , Y(InY) , Z(InZ) , Level(InLevel)
17 Пустое тело функции.
```

<a id="sym-1362617"></a>

## FCellCoord::ToString2D

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.cpp, строка 21 · function

```
FString FCellCoord::ToString2D() const
```

AST с фрагментами · строки 21–25

```
23 Вызывает check(!Z)
24 Возвращает FString::Printf(TEXT("L%d_X%" INT64_FMT "_Y%" INT64_FMT), Level, X, Y)
```

<a id="sym-1362618"></a>

## FCellCoord::ToString3D

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.cpp, строка 27 · function

```
FString FCellCoord::ToString3D() const
```

AST с фрагментами · строки 27–30

```
29 Возвращает FString::Printf(TEXT("L%d_X%" INT64_FMT "_Y%" INT64_FMT "_Z%" INT64_FMT), Level, X, Y, Z)
```

<a id="sym-1362619"></a>

## FCellCoord::operator ==

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.cpp, строка 32 · function

```
bool FCellCoord::operator ==(const FCellCoord & Other) const
```

AST · строки 32–35

```
34 Возвращает (X == Other.X) && (Y == Other.Y) && (Z == Other.Z) && (Level == Other.Level)
```

<a id="sym-1362620"></a>

## FCellCoord::GetLevelForBox

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.cpp, строка 37 · function

```
int32 FCellCoord::GetLevelForBox(const FBox & InBox,int32 InCellSize,const FVector & InOrigin)
```

AST · строки 37–59

```
39 Объявляет — const FVector Extent = InBox.GetSize();
40 Объявляет — const FVector::FReal MaxLength = Extent.GetMax();
41 Объявляет — const int32 Level = FMath::CeilToInt32(FMath::Max<FVector::FReal>(FMath::Log2(MaxLength / InCellSize), 0));
43 Если (Level)
45   Объявляет — const FCellCoord CellCoord = GetCellCoords(InBox.GetCenter(), InCellSize, Level - 1, InOrigin);
46   Объявляет — const FBox CellBounds = GetCellBounds(CellCoord, InCellSize, InOrigin);
47   Объявляет — const FVector MaxUnderLap = FVector::Max3(CellBounds.Min - InBox.Min, InBox.Max - CellBounds.Max, FVector::Zero());
48   Объявляет — const FVector::FReal MaxUnderLapLength = MaxUnderLap.GetMax();
52   Если (MaxUnderLapLength < InCellSize / 4)
54     Возвращает Level - 1
58 Возвращает Level
```

<a id="sym-1362621"></a>

## FCellCoord::GetCellCoords

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.cpp, строка 61 · function

```
FCellCoord FCellCoord::GetCellCoords(const FVector & InPos,int32 InCellSize,int32 InLevel,const FVector & InOrigin)
```

AST · строки 61–71

```
63 Вызывает check(InLevel >= 0)
64 Объявляет — const int64 CellSizeForLevel = (int64)InCellSize * (1LL << InLevel);
65 Возвращает FCellCoord( FMath::FloorToInt((InPos.X - InOrigin.X) / CellSizeForLevel), FMath::FloorToInt((InPos.Y - InOrigin.Y) / CellSizeForLevel), FMath::FloorToInt((InPos.Z - InOrigin.Z) / CellSizeForLevel), InLevel )
```

<a id="sym-1362622"></a>

## FCellCoord::GetCellBounds

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.cpp, строка 73 · function

```
FBox FCellCoord::GetCellBounds(const FCellCoord & InCellCoord,int32 InCellSize,const FVector & InOrigin)
```

AST · строки 73–84

```
75 Вызывает check(InCellCoord.Level >= 0)
76 Объявляет — const int64 CellSizeForLevel = (int64)InCellSize * (1LL << InCellCoord.Level);
77 Объявляет — const FVector Min = InOrigin + FVector( static_cast<FVector::FReal>(InCellCoord.X * CellSizeForLevel), static_cast<FVector::FReal>(InCellCoord.Y * CellSizeForLevel), static_cast<FVector::FReal>(InCellCoord.Z * CellSizeForLevel) );
82 Объявляет — const FVector Max = Min + FVector(static_cast<double>(CellSizeForLevel));
83 Возвращает FBox(Min, Max)
```

<a id="sym-1362623"></a>

## GetTypeHash

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.cpp, строка 86 · function

```
uint32 GetTypeHash(const FCellCoord & CellCoord)
```

AST · строки 86–91

```
88 Объявляет — FHashBuilder HashBuilder;
89 Операция — HashBuilder << CellCoord.X << CellCoord.Y << CellCoord.Z << CellCoord.Level
90 Возвращает HashBuilder.GetHash()
```

<a id="sym-1362624"></a>

## URuntimePartitionLHGrid::CanEditChange

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.cpp, строка 101 · function

```
bool URuntimePartitionLHGrid::CanEditChange(const FProperty * InProperty) const
```

AST · строки 101–113

```
103 Если (InProperty)
105   Объявляет — const FString PropertyName = InProperty->GetName();
106   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(URuntimePartitionLHGrid, bIs2D))
108     Возвращает HLODIndex == INDEX_NONE
112 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-1362625"></a>

## URuntimePartitionLHGrid::PreEditChange

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.cpp, строка 116 · function

```
void URuntimePartitionLHGrid::PreEditChange(FProperty * InPropertyAboutToChange)
```

AST · строки 116–120

```
118 Записывает в GPackageWasDirty значение GetPackage()->IsDirty()
119 Вызывает Super::PreEditChange(InPropertyAboutToChange)
```

<a id="sym-1362626"></a>

## URuntimePartitionLHGrid::PostEditChangeProperty

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.cpp, строка 122 · function

```
void URuntimePartitionLHGrid::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 122–156

```
124 Объявляет — const FName PropertyName = InPropertyChangedEvent.GetPropertyName();
126 Если (PropertyName == GET_MEMBER_NAME_CHECKED(URuntimePartitionLHGrid, CellSize))
128   Записывает в CellSize значение FMath::Max<int32>(CellSize, 1600)
130 Иначе
130   Если ((PropertyName == GET_MEMBER_NAME_CHECKED(URuntimePartitionLHGrid, bShowGridPreview)) || (PropertyName == GET_MEMBER_NAME_CHECKED(URuntimePartitionLHGrid, bIs2D)))
133     Вызывает WorldGridPreviewer.Reset()
135     Если (bShowGridPreview)
137       Записывает в WorldGridPreviewer значение MakeUnique<FWorldGridPreviewer>(GetTypedOuter<UWorld>(), bIs2D)
140     Если ((PropertyName == GET_MEMBER_NAME_CHECKED(URuntimePartitionLHGrid, bShowGridPreview)) && !GPackageWasDirty)
142       Вызывает GetPackage()->ClearDirtyFlag()
146 Если (WorldGridPreviewer)
148   Записывает в WorldGridPreviewer->CellSize значение CellSize
149   Записывает в WorldGridPreviewer->GridColor значение DebugColor
150   Записывает в WorldGridPreviewer->GridOffset значение Origin
151   Записывает в WorldGridPreviewer->LoadingRange значение LoadingRange
152   Вызывает WorldGridPreviewer->Update()
155 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
```

<a id="sym-1362627"></a>

## URuntimePartitionLHGrid::InitHLODRuntimePartitionFrom

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.cpp, строка 158 · function

```
void URuntimePartitionLHGrid::InitHLODRuntimePartitionFrom(const URuntimePartition * InRuntimePartition,int32 InHLODIndex)
```

AST · строки 158–165

```
160 Вызывает Super::InitHLODRuntimePartitionFrom(InRuntimePartition, InHLODIndex)
161 Объявляет — const URuntimePartitionLHGrid* RuntimePartitionLHGrid = CastChecked<const URuntimePartitionLHGrid>(InRuntimePartition);
162 Записывает в CellSize значение RuntimePartitionLHGrid->CellSize * 2
163 Записывает в bIs2D значение RuntimePartitionLHGrid->bIs2D
164 Записывает в Origin значение RuntimePartitionLHGrid->Origin
```

<a id="sym-1362628"></a>

## URuntimePartitionLHGrid::UpdateHLODRuntimePartitionFrom

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.cpp, строка 167 · function

```
void URuntimePartitionLHGrid::UpdateHLODRuntimePartitionFrom(const URuntimePartition * InRuntimePartition)
```

AST · строки 167–173

```
169 Вызывает Super::UpdateHLODRuntimePartitionFrom(InRuntimePartition)
170 Объявляет — const URuntimePartitionLHGrid* RuntimePartitionLHGrid = CastChecked<const URuntimePartitionLHGrid>(InRuntimePartition);
171 Записывает в bIs2D значение RuntimePartitionLHGrid->bIs2D
172 Записывает в Origin значение RuntimePartitionLHGrid->Origin
```

<a id="sym-1362629"></a>

## URuntimePartitionLHGrid::SetDefaultValues

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.cpp, строка 175 · function

```
void URuntimePartitionLHGrid::SetDefaultValues()
```

AST · строки 175–180

```
177 Вызывает Super::SetDefaultValues()
178 Записывает в CellSize значение LoadingRange / 2
179 Записывает в bIs2D значение true
```

<a id="sym-1362630"></a>

## URuntimePartitionLHGrid::IsValidPartitionTokens

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.cpp, строка 183 · function

```
bool URuntimePartitionLHGrid::IsValidPartitionTokens(const TArray<FName> & InPartitionTokens) const
```

AST · строки 183–186

```
185 Возвращает InPartitionTokens.Num() == 1
```

<a id="sym-1362631"></a>

## URuntimePartitionLHGrid::GenerateStreaming

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.cpp, строка 189 · function

```
bool URuntimePartitionLHGrid::GenerateStreaming(const FGenerateStreamingParams & InParams,FGenerateStreamingResult & OutResult)
```

AST · строки 189–242

```
191 Объявляет — UWorldPartition* WorldPartition = GetTypedOuter<UWorldPartition>();
192 Объявляет — UWorld* World = WorldPartition->GetWorld();
193 Объявляет — UWorld* OuterWorld = GetTypedOuter<UWorld>();
194 Объявляет — const bool bIsMainWorldPartition = (World == OuterWorld);
196 Объявляет — TMap<FCellCoord, TArray<const IStreamingGenerationContext::FActorSetInstance*>> CellsActorSetInstances;
197 Перебор — for (const IStreamingGenerationContext::FActorSetInstance* ActorSetInstance : *InParams.ActorSetInstances)
199   Если (ActorSetInstance->bIsSpatiallyLoaded)
201     Объявляет — FBox ActorSetInstanceBounds = ActorSetInstance->Bounds;
204     Если (bIs2D)
206       Записывает в ActorSetInstanceBounds.Min.Z значение 0
207       Записывает в ActorSetInstanceBounds.Max.Z значение 0
210     Объявляет — const int32 GridLevel = FCellCoord::GetLevelForBox(ActorSetInstanceBounds, CellSize, FVector(Origin.X, Origin.Y, bIs2D ? 0 : Origin.Z));
211     Объявляет — const FCellCoord CellCoord = FCellCoord::GetCellCoords(ActorSetInstanceBounds.GetCenter(), CellSize, GridLevel, FVector(Origin.X, Origin.Y, bIs2D ? 0 : Origin.Z));
212     Вызывает CellsActorSetInstances.FindOrAdd(CellCoord).Add(ActorSetInstance)
214   Иначе
216     Вызывает CellsActorSetInstances.FindOrAdd(FCellCoord::Invalid).Add(ActorSetInstance)
220 Перебор — for (auto& [CellCoord, CellActorSetInstances] : CellsActorSetInstances)
222   Объявляет — const bool bIsSpatiallyLoaded = CellCoord != FCellCoord::Invalid;
224   Объявляет — URuntimePartition::FCellDesc& CellDesc = OutResult.RuntimeCellDescs.Emplace_GetRef(CreateCellDesc(bIs2D ? CellCoord.ToString2D() : CellCoord.ToString3D(), bIsSpatiallyLoaded, CellCoord.Level, CellActorSetInstances));
226   Если (bIsSpatiallyLoaded)
228     Записывает в CellDesc.CellBounds значение FCellCoord::GetCellBounds(CellCoord, CellSize, FVector(Origin.X, Origin.Y, bIs2D ? 0 : Origin.Z))
231     Если (bIs2D)
233       Записывает в CellDesc.CellBounds.GetValue().Min.Z значение -HALF_WORLD_MAX
234       Записывает в CellDesc.CellBounds.GetValue().Max.Z значение HALF_WORLD_MAX
238   Записывает в CellDesc.bIs2D значение bIsSpatiallyLoaded && bIs2D
241 Возвращает true
```

<a id="sym-1362632"></a>

## URuntimePartitionLHGrid::AppendCellGuid

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.cpp, строка 244 · function

```
FArchive & URuntimePartitionLHGrid::AppendCellGuid(FArchive & InAr)
```

Границы Ctags · строки 244–247

```
246 Возвращает Super::AppendCellGuid(InAr) << CellSize
```

<a id="sym-1362633"></a>

## URuntimePartitionLHGrid::GetFixedGridInfo

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionLHGrid.cpp, строка 249 · function

```
TOptional<FFixedGridInfo> URuntimePartitionLHGrid::GetFixedGridInfo() const
```

AST · строки 249–257

```
251 Объявляет — FFixedGridInfo Info;
252 Записывает в Info.CellSize значение CellSize
253 Записывает в Info.Origin значение Origin
254 Записывает в Info.bIs2D значение bIs2D
256 Возвращает Info
```

<a id="sym-1362634"></a>

## URuntimePartitionLevelStreaming::IsValidPartitionTokens

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionLevelStreaming.cpp, строка 9 · function

```
bool URuntimePartitionLevelStreaming::IsValidPartitionTokens(const TArray<FName> & InPartitionTokens) const
```

AST · строки 9–12

```
11 Возвращает InPartitionTokens.Num() && (InPartitionTokens.Num() <= 2)
```

<a id="sym-1362635"></a>

## URuntimePartitionLevelStreaming::GenerateStreaming

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionLevelStreaming.cpp, строка 15 · function

```
bool URuntimePartitionLevelStreaming::GenerateStreaming(const FGenerateStreamingParams & InParams,FGenerateStreamingResult & OutResult)
```

AST · строки 15–62

```
17 Объявляет — UWorldPartition* WorldPartition = GetTypedOuter<UWorldPartition>();
18 Объявляет — UWorld* World = WorldPartition->GetWorld();
19 Объявляет — UWorld* OuterWorld = GetTypedOuter<UWorld>();
20 Объявляет — const bool bIsMainWorldPartition = (World == OuterWorld);
22 Объявляет — TMap<FName, TArray<const IStreamingGenerationContext::FActorSetInstance*>> CellsActorSetInstances;
23 Перебор — for (const IStreamingGenerationContext::FActorSetInstance* ActorSetInstance : *InParams.ActorSetInstances)
25   Объявляет — FName LevelName = NAME_Default;
26   Если (!ActorSetInstance->RuntimeGrid.IsNone())
28     Объявляет — TArray<FName> MainPartitionTokens;
29     Объявляет — TArray<FName> HLODPartitionTokens;
30     Если (UWorldPartitionRuntimeHashSet::ParseGridName(ActorSetInstance->RuntimeGrid, MainPartitionTokens, HLODPartitionTokens))
32       Если (MainPartitionTokens.Num() == 2)
34         Записывает в LevelName значение MainPartitionTokens[1]
39   Объявляет — FName CellName;
40   Если (ActorSetInstance->bIsSpatiallyLoaded)
42     Объявляет — TStringBuilder<512> StringBuilder;
43     Обновляет StringBuilder операцией += с Name.ToString()
44     Обновляет StringBuilder операцией += с TEXT("_")
45     Обновляет StringBuilder операцией += с LevelName.ToString()
46     Записывает в CellName значение *StringBuilder
48   Иначе
50     Записывает в CellName значение NAME_PersistentLevel
53   Вызывает CellsActorSetInstances.FindOrAdd(CellName).Add(ActorSetInstance)
56 Перебор — for (auto& [CellName, CellActorSetInstances] : CellsActorSetInstances)
58   Вызывает OutResult.RuntimeCellDescs.Emplace(CreateCellDesc(CellName.ToString(), CellName != NAME_PersistentLevel, 0, CellActorSetInstances))
61 Возвращает true
```

<a id="sym-1362636"></a>

## URuntimePartitionPersistent::GenerateStreaming

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/RuntimePartitionPersistent.cpp, строка 9 · function

```
bool URuntimePartitionPersistent::GenerateStreaming(const FGenerateStreamingParams & InParams,FGenerateStreamingResult & OutResult)
```

AST · строки 9–14

```
11 Объявляет — const FString CellName("Persistent");
12 Вызывает OutResult.RuntimeCellDescs.Emplace(CreateCellDesc(CellName, false, 0, *InParams.ActorSetInstances))
13 Возвращает true
```

<a id="sym-1362637"></a>

## UWorldPartitionRuntimeCellDataHashSet::DumpStateLog

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeCellDataHashSet.cpp, строка 8 · function

```
void UWorldPartitionRuntimeCellDataHashSet::DumpStateLog(FHierarchicalLogArchive & Ar) const
```

AST · строки 8–13

```
10 Вызывает Super::DumpStateLog(Ar)
12 Вызывает Ar.Printf(TEXT("Is 2D: %s"), bIs2D ? TEXT("True") : TEXT("False"))
```

<a id="sym-1362638"></a>

## FRuntimePartitionDesc::GetFirstSpatiallyLoadedHLODPartitionAncestor

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 30 · function

```
TObjectPtr<URuntimePartition> FRuntimePartitionDesc::GetFirstSpatiallyLoadedHLODPartitionAncestor(int32 HLODSetupsIndex)
```

AST · строки 30–42

```
32 Вызывает check(HLODSetupsIndex < HLODSetups.Num())
34 Цикл — for (int32 Index = HLODSetupsIndex - 1; Index >= 0; Index--)
36   Если (HLODSetups[Index].bIsSpatiallyLoaded)
38     Возвращает HLODSetups[Index].PartitionLayer
41 Возвращает MainLayer
```

<a id="sym-1362639"></a>

## FRuntimePartitionStreamingData::CreatePartitionsSpatialIndex

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 45 · function

```
void FRuntimePartitionStreamingData::CreatePartitionsSpatialIndex() const
```

AST · строки 45–116

```
47 Если (!SpatialIndex)
49   Объявляет — uint32 StaticIndexAllocatedSize = 0;
51   Объявляет — TArray<UWorldPartitionRuntimeCell*> SpatiallyLoadedCells3D;
52   Объявляет — TArray<UWorldPartitionRuntimeCell*> SpatiallyLoadedCells2D;
54   Вызывает SpatiallyLoadedCells3D.Reserve(SpatiallyLoadedCells.Num())
55   Вызывает SpatiallyLoadedCells2D.Reserve(SpatiallyLoadedCells.Num())
57   Перебор — for (UWorldPartitionRuntimeCell* Cell : SpatiallyLoadedCells)
59     Если (CastChecked<UWorldPartitionRuntimeCellDataHashSet>(Cell->RuntimeCellData)->bIs2D)
61       Вызывает SpatiallyLoadedCells2D.Add(Cell)
63     Иначе
65       Вызывает SpatiallyLoadedCells3D.Add(Cell)
69   Если (SpatiallyLoadedCells3D.Num())
71     Записывает в SpatialIndex значение MakeUnique<FStaticSpatialIndexType>()
73     Объявляет — TArray<TPair<FBox, TObjectPtr<UWorldPartitionRuntimeCell>>> PartitionsElements;
74     Вызывает Algo::Transform(SpatiallyLoadedCells3D, PartitionsElements, [](UWorldPartitionRuntimeCell* Cell) { return TPair<FBox, TObjectPtr<UWorldPartitionRuntimeCell>>(Cell->GetStreamingBounds(), Cell); })
78     Вызывает SpatialIndex->Init(MoveTemp(PartitionsElements))
79     Обновляет StaticIndexAllocatedSize операцией += с SpatialIndex->GetAllocatedSize()
82     Записывает в SpatialIndexForce2D значение MakeUnique<FStaticSpatialIndexType2D>()
84     Объявляет — TArray<TPair<FBox2D, TObjectPtr<UWorldPartitionRuntimeCell>>> PartitionsElements;
85     Вызывает Algo::Transform(SpatiallyLoadedCells3D, PartitionsElements, [](UWorldPartitionRuntimeCell* Cell) { const FBox CellBounds = Cell->GetStreamingBounds(); const FBox2D CellBounds2D = FBox2D(FVector2D(CellBounds.Min), FVector2D(CellBounds.Max)); return TPair<FBox2D, TObjectPtr<UWorldPartitionRuntimeCell>>(CellBounds2D, Cell); })
91     Вызывает SpatialIndexForce2D->Init(MoveTemp(PartitionsElements))
92     Обновляет StaticIndexAllocatedSize операцией += с SpatialIndexForce2D->GetAllocatedSize()
96   Если (SpatiallyLoadedCells2D.Num())
98     Записывает в SpatialIndex2D значение MakeUnique<FStaticSpatialIndexType2D>()
100     Объявляет — TArray<TPair<FBox2D, TObjectPtr<UWorldPartitionRuntimeCell>>> PartitionsElements;
101     Вызывает Algo::Transform(SpatiallyLoadedCells2D, PartitionsElements, [](UWorldPartitionRuntimeCell* Cell) { const FBox CellBounds = Cell->GetStreamingBounds(); const FBox2D CellBounds2D = FBox2D(FVector2D(CellBounds.Min), FVector2D(CellBounds.Max)); return TPair<FBox2D, TObjectPtr<UWorldPartitionRuntimeCell>>(CellBounds2D, Cell); })
107     Вызывает SpatialIndex2D->Init(MoveTemp(PartitionsElements))
108     Обновляет StaticIndexAllocatedSize операцией += с SpatialIndex2D->GetAllocatedSize()
112   Ветка препроцессора — #if WITH_EDITOR
113     Вызывает UE_LOGF(LogWorldPartition, Verbose, "CreatePartitionsSpatialIndex: %ls used %ls", *DebugName, *FGenericPlatformMemory::PrettyMemory(StaticIndexAllocatedSize))
```

<a id="sym-1362640"></a>

## FRuntimePartitionStreamingData::CreatePartitionsSpatialIndex::__anon3e839d220102

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 75 · function

```
FRuntimePartitionStreamingData::CreatePartitionsSpatialIndex::__anon3e839d220102(UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — []
76 Возвращает TPair<FBox, TObjectPtr<UWorldPartitionRuntimeCell>>(Cell->GetStreamingBounds(), Cell)
```

<a id="sym-1362641"></a>

## FRuntimePartitionStreamingData::CreatePartitionsSpatialIndex::__anon3e839d220202

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 86 · function

```
FRuntimePartitionStreamingData::CreatePartitionsSpatialIndex::__anon3e839d220202(UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 86–90

```
85 Захват лямбды — []
87 Объявляет — const FBox CellBounds = Cell->GetStreamingBounds();
88 Объявляет — const FBox2D CellBounds2D = FBox2D(FVector2D(CellBounds.Min), FVector2D(CellBounds.Max));
89 Возвращает TPair<FBox2D, TObjectPtr<UWorldPartitionRuntimeCell>>(CellBounds2D, Cell)
```

<a id="sym-1362642"></a>

## FRuntimePartitionStreamingData::CreatePartitionsSpatialIndex::__anon3e839d220302

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 102 · function

```
FRuntimePartitionStreamingData::CreatePartitionsSpatialIndex::__anon3e839d220302(UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 102–106

```
101 Захват лямбды — []
103 Объявляет — const FBox CellBounds = Cell->GetStreamingBounds();
104 Объявляет — const FBox2D CellBounds2D = FBox2D(FVector2D(CellBounds.Min), FVector2D(CellBounds.Max));
105 Возвращает TPair<FBox2D, TObjectPtr<UWorldPartitionRuntimeCell>>(CellBounds2D, Cell)
```

<a id="sym-1362643"></a>

## FRuntimePartitionStreamingData::DestroyPartitionsSpatialIndex

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 118 · function

```
void FRuntimePartitionStreamingData::DestroyPartitionsSpatialIndex() const
```

AST · строки 118–123

```
120 Вызывает SpatialIndex.Reset()
121 Вызывает SpatialIndexForce2D.Reset()
122 Вызывает SpatialIndex2D.Reset()
```

<a id="sym-1362644"></a>

## FRuntimePartitionStreamingData::GetLoadingRange

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 125 · function

```
int32 FRuntimePartitionStreamingData::GetLoadingRange() const
```

AST · строки 125–135

```
127 Ветка препроцессора — #if !UE_BUILD_SHIPPING
128   Объявляет — int32 OverriddenLoadingRange;
129   Если (UWorldPartitionSubsystem::GetOverrideLoadingRange(Name, OverriddenLoadingRange))
131     Возвращает OverriddenLoadingRange
134 Возвращает LoadingRange
```

<a id="sym-1362645"></a>

## URuntimeHashSetExternalStreamingObject::CreatePartitionsSpatialIndex

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 137 · function

```
void URuntimeHashSetExternalStreamingObject::CreatePartitionsSpatialIndex() const
```

AST · строки 137–143

```
139 Перебор — for (const FRuntimePartitionStreamingData& StreamingData : RuntimeStreamingData)
141   Вызывает StreamingData.CreatePartitionsSpatialIndex()
```

<a id="sym-1362646"></a>

## URuntimeHashSetExternalStreamingObject::DestroyPartitionsSpatialIndex

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 145 · function

```
void URuntimeHashSetExternalStreamingObject::DestroyPartitionsSpatialIndex() const
```

AST · строки 145–151

```
147 Перебор — for (const FRuntimePartitionStreamingData& StreamingData : RuntimeStreamingData)
149   Вызывает StreamingData.DestroyPartitionsSpatialIndex()
```

<a id="sym-1362647"></a>

## URuntimeHashSetExternalStreamingObject::DumpStateLog

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 154 · function

```
void URuntimeHashSetExternalStreamingObject::DumpStateLog(FHierarchicalLogArchive & Ar)
```

AST · строки 154–197

```
156 Вызывает Super::DumpStateLog(Ar)
158 Объявляет — TArray<const UWorldPartitionRuntimeCell*> StreamingCells;
159 Перебор — for (const FRuntimePartitionStreamingData& StreamingData : RuntimeStreamingData)
161   Объявляет — auto HandleStreamingCell = [&StreamingCells](UWorldPartitionRuntimeCell* StreamingCell) { if (!StreamingCell->IsAlwaysLoaded() || !IsRunningCookCommandlet()) { StreamingCells.Add(StreamingCell); } };
169   Перебор — for (UWorldPartitionRuntimeCell* StreamingCell : StreamingData.SpatiallyLoadedCells)
171     Вызывает HandleStreamingCell(StreamingCell)
174   Перебор — for (UWorldPartitionRuntimeCell* StreamingCell : StreamingData.NonSpatiallyLoadedCells)
176     Вызывает HandleStreamingCell(StreamingCell)
180 Вызывает StreamingCells.Sort([this](const UWorldPartitionRuntimeCell& A, const UWorldPartitionRuntimeCell& B) { if (A.IsAlwaysLoaded() == B.IsAlwaysLoaded()) { return A.GetFName().LexicalLess(B.GetFName()); } return A.IsAlwaysLoaded() > B.IsAlwaysLoaded(); })
190 Перебор — for (const UWorldPartitionRuntimeCell* StreamingCell : StreamingCells)
192   Объявляет — FHierarchicalLogArchive::FIndentScope CellIndentScope = Ar.PrintfIndent(TEXT("Content of Cell %s (%s)"), *StreamingCell->GetDebugName(), *StreamingCell->GetName());
193   Вызывает StreamingCell->DumpStateLog(Ar)
196 Вызывает Ar.Printf(TEXT(""))
```

<a id="sym-1362648"></a>

## URuntimeHashSetExternalStreamingObject::DumpStateLog::__anon3e839d220402

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 162 · function

```
URuntimeHashSetExternalStreamingObject::DumpStateLog::__anon3e839d220402(UWorldPartitionRuntimeCell* StreamingCell)
```

Лямбда AST · строки 162–167

```
161 Захват лямбды — [&StreamingCells]
163 Если (!StreamingCell->IsAlwaysLoaded() || !IsRunningCookCommandlet())
165   Вызывает StreamingCells.Add(StreamingCell)
```

<a id="sym-1362649"></a>

## URuntimeHashSetExternalStreamingObject::DumpStateLog::__anon3e839d220502

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 181 · function

```
URuntimeHashSetExternalStreamingObject::DumpStateLog::__anon3e839d220502(const UWorldPartitionRuntimeCell& A, const UWorldPartitionRuntimeCell& B)
```

Лямбда AST · строки 181–188

```
180 Захват лямбды — [this]
182 Если (A.IsAlwaysLoaded() == B.IsAlwaysLoaded())
184   Возвращает A.GetFName().LexicalLess(B.GetFName())
187 Возвращает A.IsAlwaysLoaded() > B.IsAlwaysLoaded()
```

<a id="sym-1362650"></a>

## URuntimeHashSetExternalStreamingObject::AddReferencedObjects

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 200 · function

```
void URuntimeHashSetExternalStreamingObject::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 200–224

```
202 Ветка препроцессора — #if WITH_EDITOR
203   Объявляет — URuntimeHashSetExternalStreamingObject* This = CastChecked<URuntimeHashSetExternalStreamingObject>(InThis);
204   Перебор — for (const FRuntimePartitionStreamingData& StreamingData : This->RuntimeStreamingData)
206     Если (StreamingData.SpatialIndex.IsValid())
208       Вызывает StreamingData.SpatialIndex->AddReferencedObjects(Collector)
211     Если (StreamingData.SpatialIndexForce2D.IsValid())
213       Вызывает StreamingData.SpatialIndexForce2D->AddReferencedObjects(Collector)
216     Если (StreamingData.SpatialIndex2D.IsValid())
218       Вызывает StreamingData.SpatialIndex2D->AddReferencedObjects(Collector)
223 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-1362651"></a>

## UWorldPartitionRuntimeHashSet::UWorldPartitionRuntimeHashSet

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 226 · function

```
UWorldPartitionRuntimeHashSet::UWorldPartitionRuntimeHashSet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 226–241

```
227 Инициализирует — : Super(ObjectInitializer)
229 Ветка препроцессора — #if WITH_EDITOR
230   Если (HasAnyFlags(RF_ClassDefaultObject))
232     Если (UClass* RuntimeSpatialHashClass = FindObject<UClass>(nullptr, TEXT("/Script/Engine.WorldPartitionRuntimeSpatialHash")))
234       Вызывает RegisterWorldPartitionRuntimeHashConverter(RuntimeSpatialHashClass, GetClass(), [](const UWorldPartitionRuntimeHash* SrcHash) -> UWorldPartitionRuntimeHash* { return CreateFrom(SrcHash); })
```

<a id="sym-1362652"></a>

## UWorldPartitionRuntimeHashSet::UWorldPartitionRuntimeHashSet::__anon3e839d220602

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 235 · function

```
UWorldPartitionRuntimeHash * UWorldPartitionRuntimeHashSet::UWorldPartitionRuntimeHashSet::__anon3e839d220602(const UWorldPartitionRuntimeHash* SrcHash)
```

Лямбда AST · строки 235–237

```
234 Захват лямбды — []
236 Возвращает CreateFrom(SrcHash)
```

<a id="sym-1362653"></a>

## UWorldPartitionRuntimeHashSet::OnBeginPlay

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 243 · function

```
void UWorldPartitionRuntimeHashSet::OnBeginPlay()
```

AST · строки 243–261

```
245 Вызывает Super::OnBeginPlay()
247 Если (GetTypedOuter<UWorld>()->IsGameWorld())
249   Вызывает ForEachStreamingData([this](const FRuntimePartitionStreamingData& StreamingData) { #if !WITH_EDITOR FRuntimePartitionStreamingData& NonConstStreamingData = (const_cast<FRuntimePartitionStreamingData&>(StreamingData)); RemoveIrrelevantCells(NonConstStreamingData); #endif StreamingData.CreatePartitionsSpatialIndex(); return true; })
260 Вызывает UpdateRuntimeDataGridMap()
```

<a id="sym-1362654"></a>

## UWorldPartitionRuntimeHashSet::OnBeginPlay::__anon3e839d220702

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 250 · function

```
UWorldPartitionRuntimeHashSet::OnBeginPlay::__anon3e839d220702(const FRuntimePartitionStreamingData& StreamingData)
```

Лямбда AST · строки 250–257

```
249 Захват лямбды — [this]
251 Ветка препроцессора — #if !WITH_EDITOR
252   Объявляет — FRuntimePartitionStreamingData& NonConstStreamingData = (const_cast<FRuntimePartitionStreamingData&>(StreamingData));
253   Вызывает RemoveIrrelevantCells(NonConstStreamingData)
255 Вызывает StreamingData.CreatePartitionsSpatialIndex()
256 Возвращает true
```

<a id="sym-1362655"></a>

## UWorldPartitionRuntimeHashSet::SetDefaultValues

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 264 · function

```
void UWorldPartitionRuntimeHashSet::SetDefaultValues()
```

AST · строки 264–303

```
266 Вызывает check(RuntimePartitions.IsEmpty())
268 Объявляет — FRuntimePartitionDesc& RuntimePartitionDesc = RuntimePartitions.AddDefaulted_GetRef();
269 Записывает в RuntimePartitionDesc.Name значение TEXT("MainPartition")
271 Записывает в RuntimePartitionDesc.MainLayer значение NewObject<URuntimePartitionLHGrid>(this, NAME_None)
272 Записывает в RuntimePartitionDesc.MainLayer->Name значение RuntimePartitionDesc.Name
273 Вызывает RuntimePartitionDesc.MainLayer->SetDefaultValues()
275 Объявляет — UWorldPartition* WorldPartition = GetTypedOuter<UWorldPartition>();
276 Вызывает check(WorldPartition)
278 Если (const UHLODLayer* HLODLayer = WorldPartition->GetDefaultHLODLayer())
280   Объявляет — uint32 HLODIndex = 0;
281   Цикл с условием — while (HLODLayer)
283     Объявляет — FRuntimePartitionHLODSetup& HLODSetup = RuntimePartitionDesc.HLODSetups.AddDefaulted_GetRef();
285     Записывает в HLODSetup.Name значение HLODLayer->GetFName()
286     Записывает в HLODSetup.HLODLayers значение { HLODLayer }
288     Объявляет — URuntimePartitionLHGrid* HLODLHGrid = NewObject<URuntimePartitionLHGrid>(this, NAME_None);
289     Записывает в HLODLHGrid->CellSize значение CastChecked<URuntimePartitionLHGrid>(RuntimePartitionDesc.MainLayer)->CellSize * (2 << HLODIndex)
290     Записывает в HLODLHGrid->LoadingRange значение RuntimePartitionDesc.MainLayer->LoadingRange * (2 << HLODIndex)
292     Записывает в HLODSetup.PartitionLayer значение HLODLHGrid
293     Записывает в HLODSetup.PartitionLayer->Name значение HLODSetup.Name
294     Записывает в HLODSetup.PartitionLayer->bBlockOnSlowStreaming значение false
295     Записывает в HLODSetup.PartitionLayer->bClientOnlyVisible значение true
296     Записывает в HLODSetup.PartitionLayer->Priority значение 0
297     Записывает в HLODSetup.PartitionLayer->HLODIndex значение HLODIndex
299     Записывает в HLODLayer значение HLODLayer->GetParentLayer()
300     Операция — HLODIndex++
```

<a id="sym-1362656"></a>

## UWorldPartitionRuntimeHashSet::FlushStreamingContent

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 305 · function

```
void UWorldPartitionRuntimeHashSet::FlushStreamingContent()
```

AST · строки 305–310

```
307 Вызывает Super::FlushStreamingContent()
308 Вызывает RuntimeStreamingData.Empty()
309 Вызывает UpdateRuntimeDataGridMap()
```

<a id="sym-1362657"></a>

## UWorldPartitionRuntimeHashSet::GetDefaultGrid

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 312 · function

```
FName UWorldPartitionRuntimeHashSet::GetDefaultGrid() const
```

AST · строки 312–315

```
314 Возвращает RuntimePartitions.Num() ? RuntimePartitions[0].Name : NAME_None
```

<a id="sym-1362658"></a>

## UWorldPartitionRuntimeHashSet::IsValidGrid

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 317 · function

```
bool UWorldPartitionRuntimeHashSet::IsValidGrid(FName GridName,const UClass * ActorClass) const
```

AST · строки 317–320

```
319 Возвращает GridName.IsNone() || !!ResolveRuntimePartition(GridName)
```

<a id="sym-1362659"></a>

## UWorldPartitionRuntimeHashSet::ResolveRuntimePartition

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 323 · function

```
const URuntimePartition * UWorldPartitionRuntimeHashSet::ResolveRuntimePartition(FName GridName,bool bMainPartitionLayer) const
```

AST · строки 323–375

```
325 Объявляет — TArray<FName> MainPartitionTokens;
326 Объявляет — TArray<FName> HLODPartitionTokens;
329 Если (ParseGridName(GridName, MainPartitionTokens, HLODPartitionTokens))
332   Если (MainPartitionTokens[0].IsNone())
334     Если (RuntimePartitions.IsValidIndex(0))
336       Возвращает RuntimePartitions[0].MainLayer
338     Иначе
340       Возвращает nullptr
345   Объявляет — const FRuntimePartitionDesc* FoundRuntimePartitionDesc = RuntimePartitions.FindByPredicate([&MainPartitionTokens](const FRuntimePartitionDesc& RuntimePartitionDesc) { return RuntimePartitionDesc.Name == MainPartitionTokens[0]; });
350   Если (!FoundRuntimePartitionDesc || !FoundRuntimePartitionDesc->MainLayer || !FoundRuntimePartitionDesc->MainLayer->IsValidPartitionTokens(MainPartitionTokens))
352     Возвращает nullptr
356   Если (!bMainPartitionLayer && HLODPartitionTokens.IsValidIndex(0) && !HLODPartitionTokens[0].IsNone())
358     Объявляет — const FRuntimePartitionHLODSetup* FoundRuntimePartitionHLODSetup = FoundRuntimePartitionDesc->HLODSetups.FindByPredicate([&HLODPartitionTokens](const FRuntimePartitionHLODSetup& RuntimePartitionHLODSetup) { return RuntimePartitionHLODSetup.Name == HLODPartitionTokens[0]; });
363     Если (!FoundRuntimePartitionHLODSetup || !FoundRuntimePartitionHLODSetup->PartitionLayer || !FoundRuntimePartitionHLODSetup->PartitionLayer->IsValidPartitionTokens(HLODPartitionTokens))
365       Возвращает nullptr
368     Возвращает FoundRuntimePartitionHLODSetup->PartitionLayer
371   Возвращает FoundRuntimePartitionDesc->MainLayer
374 Возвращает nullptr
```

<a id="sym-1362660"></a>

## UWorldPartitionRuntimeHashSet::ResolveRuntimePartition::__anon3e839d220802

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 346 · function

```
UWorldPartitionRuntimeHashSet::ResolveRuntimePartition::__anon3e839d220802(const FRuntimePartitionDesc& RuntimePartitionDesc)
```

Лямбда AST · строки 346–348

```
345 Захват лямбды — [&MainPartitionTokens]
347 Возвращает RuntimePartitionDesc.Name == MainPartitionTokens[0]
```

<a id="sym-1362661"></a>

## UWorldPartitionRuntimeHashSet::ResolveRuntimePartition::__anon3e839d220902

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 359 · function

```
UWorldPartitionRuntimeHashSet::ResolveRuntimePartition::__anon3e839d220902(const FRuntimePartitionHLODSetup& RuntimePartitionHLODSetup)
```

Лямбда AST · строки 359–361

```
358 Захват лямбды — [&HLODPartitionTokens]
360 Возвращает RuntimePartitionHLODSetup.Name == HLODPartitionTokens[0]
```

<a id="sym-1362662"></a>

## UWorldPartitionRuntimeHashSet::IsValidHLODLayer

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 378 · function

```
bool UWorldPartitionRuntimeHashSet::IsValidHLODLayer(FName GridName,const FSoftObjectPath & HLODLayerPath) const
```

AST · строки 378–381

```
380 Возвращает ResolveRuntimePartitionForHLODLayer(GridName, HLODLayerPath) != nullptr
```

<a id="sym-1362663"></a>

## UWorldPartitionRuntimeHashSet::GetFixedGridInfo

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 383 · function

```
TOptional<FFixedGridInfo> UWorldPartitionRuntimeHashSet::GetFixedGridInfo(FName InGridName) const
```

AST · строки 383–387

```
385 Объявляет — const URuntimePartition* Partition = ResolveRuntimePartition(InGridName, /*bMainPartitionLayer*/ true);
386 Возвращает Partition ? Partition->GetFixedGridInfo() : TOptional<FFixedGridInfo>{}
```

<a id="sym-1362664"></a>

## UWorldPartitionRuntimeHashSet::ResolveRuntimePartitionForHLODLayer

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 389 · function

```
const URuntimePartition * UWorldPartitionRuntimeHashSet::ResolveRuntimePartitionForHLODLayer(FName GridName,const FSoftObjectPath & HLODLayerPath) const
```

AST · строки 389–435

```
391 Объявляет — const URuntimePartition* RuntimePartition = nullptr;
393 Если (!RuntimePartitions.IsEmpty())
395   Если (const UHLODLayer* HLODLayer = Cast<UHLODLayer>(HLODLayerPath.ResolveObject()))
398     Объявляет — int32 RuntimePartitionIndex = GridName.IsNone() ? 0 : INDEX_NONE;
400     Если (RuntimePartitionIndex == INDEX_NONE)
402       Объявляет — TArray<FName> PartitionTokens;
403       Объявляет — TArray<FName> HLODPartitionTokens;
406       Если (ParseGridName(GridName, PartitionTokens, HLODPartitionTokens))
408         Объявляет — int32 RuntimePartitionIndexLookup = 0;
409         Перебор — for (const FRuntimePartitionDesc& RuntimePartitionDesc : RuntimePartitions)
411           Если (RuntimePartitionDesc.Name == PartitionTokens[0])
413             Записывает в RuntimePartitionIndex значение RuntimePartitionIndexLookup
414             Выходит из ближайшего цикла или switch — break;
417           Операция — RuntimePartitionIndexLookup++
422     Если (RuntimePartitionIndex != INDEX_NONE)
424       Объявляет — const FRuntimePartitionHLODSetup* FoundRuntimePartitionHLODSetup = RuntimePartitions[RuntimePartitionIndex].HLODSetups.FindByPredicate([&HLODLayer](const FRuntimePartitionHLODSetup& RuntimePartitionHLODSetup) { return RuntimePartitionHLODSetup.HLODLayers.Contains(HLODLayer); });
429       Записывает в RuntimePartition значение FoundRuntimePartitionHLODSetup ? FoundRuntimePartitionHLODSetup->PartitionLayer.Get() : nullptr
434 Возвращает RuntimePartition
```

<a id="sym-1362665"></a>

## UWorldPartitionRuntimeHashSet::ResolveRuntimePartitionForHLODLayer::__anon3e839d220a02

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 425 · function

```
UWorldPartitionRuntimeHashSet::ResolveRuntimePartitionForHLODLayer::__anon3e839d220a02(const FRuntimePartitionHLODSetup& RuntimePartitionHLODSetup)
```

Лямбда AST · строки 425–427

```
424 Захват лямбды — [&HLODLayer]
426 Возвращает RuntimePartitionHLODSetup.HLODLayers.Contains(HLODLayer)
```

<a id="sym-1362666"></a>

## UWorldPartitionRuntimeHashSet::ParseGridName

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 438 · function

```
bool UWorldPartitionRuntimeHashSet::ParseGridName(FName GridName,TArray<FName> & MainPartitionTokens,TArray<FName> & HLODPartitionTokens)
```

AST · строки 438–474

```
441 Если (GridName.IsNone())
443   Вызывает MainPartitionTokens.Add(NAME_None)
444   Возвращает true
448 Объявляет — TArray<FString> GridNameTokens;
449 Если (!GridName.ToString().ParseIntoArray(GridNameTokens, TEXT(":")))
451   Вызывает GridNameTokens.Add(GridName.ToString())
455 Если (GridNameTokens.Num() > 2)
457   Возвращает false
461 Объявляет — TArray<FString> MainPartitionTokensStr;
462 Если (GridNameTokens[0].ParseIntoArray(MainPartitionTokensStr, TEXT(".")))
464   Вызывает Algo::Transform(MainPartitionTokensStr, MainPartitionTokens, [](const FString& GridName) { return *GridName; })
468 Если (GridNameTokens.IsValidIndex(1))
470   Вызывает HLODPartitionTokens.Add(*GridNameTokens[1])
473 Возвращает true
```

<a id="sym-1362667"></a>

## UWorldPartitionRuntimeHashSet::ParseGridName::__anon3e839d220b02

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 464 · function

```
UWorldPartitionRuntimeHashSet::ParseGridName::__anon3e839d220b02(const FString& GridName)
```

Лямбда AST · строки 464–464

```
464 Захват лямбды — []
464 Возвращает *GridName
```

<a id="sym-1362668"></a>

## UWorldPartitionRuntimeHashSet::HasStreamingContent

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 477 · function

```
bool UWorldPartitionRuntimeHashSet::HasStreamingContent() const
```

AST · строки 477–480

```
479 Возвращает !RuntimeStreamingData.IsEmpty()
```

<a id="sym-1362669"></a>

## UWorldPartitionRuntimeHashSet::StoreStreamingContentToExternalStreamingObject

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 482 · function

```
void UWorldPartitionRuntimeHashSet::StoreStreamingContentToExternalStreamingObject(URuntimeHashExternalStreamingObjectBase * OutExternalStreamingObject)
```

AST · строки 482–503

```
484 Вызывает check(!RuntimeStreamingData.IsEmpty())
486 Вызывает Super::StoreStreamingContentToExternalStreamingObject(OutExternalStreamingObject)
488 Объявляет — URuntimeHashSetExternalStreamingObject* StreamingObject = CastChecked<URuntimeHashSetExternalStreamingObject>(OutExternalStreamingObject);
489 Записывает в StreamingObject->RuntimeStreamingData значение MoveTemp(RuntimeStreamingData)
491 Перебор — for (FRuntimePartitionStreamingData& StreamingData : StreamingObject->RuntimeStreamingData)
493   Перебор — for (UWorldPartitionRuntimeCell* Cell : StreamingData.SpatiallyLoadedCells)
495     Вызывает Cell->Rename(nullptr, StreamingObject, REN_DoNotDirty)
498   Перебор — for (UWorldPartitionRuntimeCell* Cell : StreamingData.NonSpatiallyLoadedCells)
500     Вызывает Cell->Rename(nullptr, StreamingObject, REN_DoNotDirty)
```

<a id="sym-1362670"></a>

## UWorldPartitionRuntimeHashSet::InjectExternalStreamingObject

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 506 · function

```
bool UWorldPartitionRuntimeHashSet::InjectExternalStreamingObject(URuntimeHashExternalStreamingObjectBase * ExternalStreamingObject)
```

AST · строки 506–525

```
508 Если (Super::InjectExternalStreamingObject(ExternalStreamingObject))
510   Объявляет — URuntimeHashSetExternalStreamingObject* HashSetExternalStreamingObject = CastChecked<URuntimeHashSetExternalStreamingObject>(ExternalStreamingObject);
512   Ветка препроцессора — #if !WITH_EDITOR
513     Перебор — for (FRuntimePartitionStreamingData& StreamingData : HashSetExternalStreamingObject->RuntimeStreamingData)
515       Вызывает RemoveIrrelevantCells(StreamingData)
519   Вызывает HashSetExternalStreamingObject->CreatePartitionsSpatialIndex()
520   Вызывает UpdateRuntimeDataGridMap()
521   Возвращает true
524 Возвращает false
```

<a id="sym-1362671"></a>

## UWorldPartitionRuntimeHashSet::RemoveExternalStreamingObject

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 527 · function

```
bool UWorldPartitionRuntimeHashSet::RemoveExternalStreamingObject(URuntimeHashExternalStreamingObjectBase * ExternalStreamingObject)
```

AST · строки 527–538

```
529 Если (Super::RemoveExternalStreamingObject(ExternalStreamingObject))
531   Объявляет — URuntimeHashSetExternalStreamingObject* HashSetExternalStreamingObject = CastChecked<URuntimeHashSetExternalStreamingObject>(ExternalStreamingObject);
532   Вызывает HashSetExternalStreamingObject->DestroyPartitionsSpatialIndex()
533   Вызывает UpdateRuntimeDataGridMap()
534   Возвращает true
537 Возвращает false
```

<a id="sym-1362672"></a>

## UWorldPartitionRuntimeHashSet::ForEachStreamingCells

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 541 · function

```
void UWorldPartitionRuntimeHashSet::ForEachStreamingCells(TFunctionRef<bool (const UWorldPartitionRuntimeCell *)> Func) const
```

AST · строки 541–559

```
543 Объявляет — auto ForEachCells = [this, &Func](const TArray<TObjectPtr<UWorldPartitionRuntimeCell>>& InCells) { for (UWorldPartitionRuntimeCell* Cell : InCells) { if (!Func(Cell)) { return false; } } return true; };
555 Вызывает ForEachStreamingData([&ForEachCells](const FRuntimePartitionStreamingData& StreamingData) { return ForEachCells(StreamingData.SpatiallyLoadedCells) && ForEachCells(StreamingData.NonSpatiallyLoadedCells); })
```

<a id="sym-1362673"></a>

## UWorldPartitionRuntimeHashSet::ForEachStreamingCells::__anon3e839d220c02

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 544 · function

```
UWorldPartitionRuntimeHashSet::ForEachStreamingCells::__anon3e839d220c02(const TArray<TObjectPtr<UWorldPartitionRuntimeCell>>& InCells)
```

Лямбда AST · строки 544–553

```
543 Захват лямбды — [this, &Func]
545 Перебор — for (UWorldPartitionRuntimeCell* Cell : InCells)
547   Если (!Func(Cell))
549     Возвращает false
552 Возвращает true
```

<a id="sym-1362674"></a>

## UWorldPartitionRuntimeHashSet::ForEachStreamingCells::__anon3e839d220d02

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 556 · function

```
UWorldPartitionRuntimeHashSet::ForEachStreamingCells::__anon3e839d220d02(const FRuntimePartitionStreamingData& StreamingData)
```

Лямбда AST · строки 556–558

```
555 Захват лямбды — [&ForEachCells]
557 Возвращает ForEachCells(StreamingData.SpatiallyLoadedCells) && ForEachCells(StreamingData.NonSpatiallyLoadedCells)
```

<a id="sym-1362675"></a>

## UWorldPartitionRuntimeHashSet::ForEachStreamingCellsQuery

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 561 · function

```
void UWorldPartitionRuntimeHashSet::ForEachStreamingCellsQuery(const FWorldPartitionStreamingQuerySource & QuerySource,TFunctionRef<bool (const UWorldPartitionRuntimeCell *)> Func,FWorldPartitionQueryCache * QueryCache) const
```

AST · строки 561–653

```
563 Объявляет — auto ShouldAddCell = [this](const UWorldPartitionRuntimeCell* Cell, const FWorldPartitionStreamingQuerySource& QuerySource) { if (IsCellRelevantFor(Cell->GetClientOnlyVisible())) { if (Cell->HasDataLayers()) { if (QuerySource.bIncludeAnyDataLayer) { return true; } if (!QuerySource.DataLayers.IsEmpty() && Cell->GetDataLayers().FindByPredicate([&](const FName& DataLayerName) { return QuerySource.DataLayers.Contains(DataLayerName); })) { return true; } } else if (!QuerySource.bDataLayersOnly) { return true; } } return false; };
589 Объявляет — auto ForEachSpatiallyLoadedCells = [&ShouldAddCell, QueryCache, &QuerySource, &Func]<typename SpatialIndexType>(SpatialIndexType* InSpatialIndex, int32 InLoadingRange) { if (InSpatialIndex) { QuerySource.ForEachShape(InLoadingRange, false, [InSpatialIndex, QueryCache, &ShouldAddCell, &QuerySource, &Func](const FSphericalSector& Shape) { auto ForEachIntersectingElement = [InSpatialIndex, QueryCache, &ShouldAddCell, &Shape, &QuerySource, &Func]<typename ShapeType>(const ShapeType& InShape) { InSpatialIndex->ForEachIntersectingElement(InShape, [QueryCache, &ShouldAddCell, &Shape, &QuerySource, &Func](UWorldPartitionRuntimeCell* RuntimeCell) { if (QueryCache) { QueryCache->AddCellInfo(RuntimeCell, Shape); } return !ShouldAddCell(RuntimeCell, QuerySource) || Func(RuntimeCell); }); }; if (Shape.IsSphere()) { const FStaticSpatialIndex::FSphere Sphere(Shape.GetCenter(), Shape.GetRadius()); ForEachIntersectingElement(Sphere); } else { const FStaticSpatialIndex::FCone Cone(Shape.GetCenter(), Shape.GetAxis(), Shape.GetRadius(), Shape.GetAngle()); ForEachIntersectingElement(Cone); } }); } return true; };
624 Объявляет — auto ForEachNonSpatiallyLoadedCells = [this, &ShouldAddCell, &QuerySource, &Func](const TArray<TObjectPtr<UWorldPartitionRuntimeCell>>& InNonSpatiallyLoadedCells) { if (!bQueryNonSpatialCells) { return true; } for (const UWorldPartitionRuntimeCell* Cell : InNonSpatiallyLoadedCells) { if (ShouldAddCell(Cell, QuerySource)) { if (!Func(Cell)) { return false; } } } return true; };
643 Вызывает ForEachStreamingData([&QuerySource, &ForEachSpatiallyLoadedCells, &ForEachNonSpatiallyLoadedCells](const FRuntimePartitionStreamingData& StreamingData) { if (FStreamingSourceShapeHelper::IsSourceAffectingGrid(QuerySource.TargetGrids, QuerySource.TargetBehavior, StreamingData.Name)) { return ForEachSpatiallyLoadedCells(StreamingData.SpatialIndex.Get(), StreamingData.GetLoadingRange()) && ForEachSpatiallyLoadedCells(StreamingData.SpatialIndex2D.Get(), StreamingData.GetLoadingRange()) && ForEachNonSpatiallyLoadedCells(StreamingData.NonSpatiallyLoadedCells); } return true; })
```

<a id="sym-1362676"></a>

## UWorldPartitionRuntimeHashSet::ForEachStreamingCellsQuery::__anon3e839d220e02

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 564 · function

```
UWorldPartitionRuntimeHashSet::ForEachStreamingCellsQuery::__anon3e839d220e02(const UWorldPartitionRuntimeCell* Cell, const FWorldPartitionStreamingQuerySource& QuerySource)
```

Лямбда AST · строки 564–587

```
563 Захват лямбды — [this]
565 Если (IsCellRelevantFor(Cell->GetClientOnlyVisible()))
567   Если (Cell->HasDataLayers())
569     Если (QuerySource.bIncludeAnyDataLayer)
571       Возвращает true
574     Если (!QuerySource.DataLayers.IsEmpty() && Cell->GetDataLayers().FindByPredicate([&](const FName& DataLayerName) { return QuerySource.DataLayers.Contains(DataLayerName); }))
577       Возвращает true
580   Иначе
580     Если (!QuerySource.bDataLayersOnly)
582       Возвращает true
586 Возвращает false
```

<a id="sym-1362677"></a>

## UWorldPartitionRuntimeHashSet::ForEachStreamingCellsQuery::__anon3e839d220e02::__anon3e839d220f02

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 575 · function

```
UWorldPartitionRuntimeHashSet::ForEachStreamingCellsQuery::__anon3e839d220e02::__anon3e839d220f02(const FName& DataLayerName)
```

Лямбда AST · строки 575–575

```
575 Захват лямбды — [&]
575 Возвращает QuerySource.DataLayers.Contains(DataLayerName)
```

<a id="sym-1362678"></a>

## UWorldPartitionRuntimeHashSet::ForEachStreamingCellsQuery::__anon3e839d221002

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 594 · function

```
UWorldPartitionRuntimeHashSet::ForEachStreamingCellsQuery::__anon3e839d221002(const FSphericalSector& Shape)
```

Лямбда AST · строки 594–618

```
593 Захват лямбды — [InSpatialIndex, QueryCache, &ShouldAddCell, &QuerySource, &Func]
595 Объявляет — auto ForEachIntersectingElement = [InSpatialIndex, QueryCache, &ShouldAddCell, &Shape, &QuerySource, &Func]<typename ShapeType>(const ShapeType& InShape) { InSpatialIndex->ForEachIntersectingElement(InShape, [QueryCache, &ShouldAddCell, &Shape, &QuerySource, &Func](UWorldPartitionRuntimeCell* RuntimeCell) { if (QueryCache) { QueryCache->AddCellInfo(RuntimeCell, Shape); } return !ShouldAddCell(RuntimeCell, QuerySource) || Func(RuntimeCell); }); };
608 Если (Shape.IsSphere())
610   Объявляет — const FStaticSpatialIndex::FSphere Sphere(Shape.GetCenter(), Shape.GetRadius());
611   Вызывает ForEachIntersectingElement(Sphere)
613 Иначе
615   Объявляет — const FStaticSpatialIndex::FCone Cone(Shape.GetCenter(), Shape.GetAxis(), Shape.GetRadius(), Shape.GetAngle());
616   Вызывает ForEachIntersectingElement(Cone)
```

<a id="sym-1362679"></a>

## UWorldPartitionRuntimeHashSet::ForEachStreamingCellsQuery::__anon3e839d221002::__anon3e839d221102

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 598 · function

```
UWorldPartitionRuntimeHashSet::ForEachStreamingCellsQuery::__anon3e839d221002::__anon3e839d221102(UWorldPartitionRuntimeCell* RuntimeCell)
```

Лямбда AST · строки 598–605

```
597 Захват лямбды — [QueryCache, &ShouldAddCell, &Shape, &QuerySource, &Func]
599 Если (QueryCache)
601   Вызывает QueryCache->AddCellInfo(RuntimeCell, Shape)
604 Возвращает !ShouldAddCell(RuntimeCell, QuerySource) || Func(RuntimeCell)
```

<a id="sym-1362680"></a>

## UWorldPartitionRuntimeHashSet::ForEachStreamingCellsQuery::__anon3e839d221202

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 625 · function

```
UWorldPartitionRuntimeHashSet::ForEachStreamingCellsQuery::__anon3e839d221202(const TArray<TObjectPtr<UWorldPartitionRuntimeCell>>& InNonSpatiallyLoadedCells)
```

Лямбда AST · строки 625–641

```
624 Захват лямбды — [this, &ShouldAddCell, &QuerySource, &Func]
626 Если (!bQueryNonSpatialCells)
628   Возвращает true
630 Перебор — for (const UWorldPartitionRuntimeCell* Cell : InNonSpatiallyLoadedCells)
632   Если (ShouldAddCell(Cell, QuerySource))
634     Если (!Func(Cell))
636       Возвращает false
640 Возвращает true
```

<a id="sym-1362681"></a>

## UWorldPartitionRuntimeHashSet::ForEachStreamingCellsQuery::__anon3e839d221302

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 644 · function

```
UWorldPartitionRuntimeHashSet::ForEachStreamingCellsQuery::__anon3e839d221302(const FRuntimePartitionStreamingData& StreamingData)
```

Лямбда AST · строки 644–652

```
643 Захват лямбды — [&QuerySource, &ForEachSpatiallyLoadedCells, &ForEachNonSpatiallyLoadedCells]
645 Если (FStreamingSourceShapeHelper::IsSourceAffectingGrid(QuerySource.TargetGrids, QuerySource.TargetBehavior, StreamingData.Name))
647   Возвращает ForEachSpatiallyLoadedCells(StreamingData.SpatialIndex.Get(), StreamingData.GetLoadingRange()) && ForEachSpatiallyLoadedCells(StreamingData.SpatialIndex2D.Get(), StreamingData.GetLoadingRange()) && ForEachNonSpatiallyLoadedCells(StreamingData.NonSpatiallyLoadedCells)
651 Возвращает true
```

<a id="sym-1362682"></a>

## UWorldPartitionRuntimeHashSet::ForEachStreamingCellsSources

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 655 · function

```
void UWorldPartitionRuntimeHashSet::ForEachStreamingCellsSources(const TArray<FWorldPartitionStreamingSource> & Sources,TFunctionRef<bool (const UWorldPartitionRuntimeCell *,EStreamingSourceTargetState)> Func,const FWorldPartitionStreamingContext & InContext) const
```

AST с фрагментами · строки 655–784

```
658 Объявляет — const FWorldPartitionStreamingContext StackContext = !InContext.IsValid() ? FWorldPartitionStreamingContext::Create(GetTypedOuter<UWorld>()) : FWorldPartitionStreamingContext();
659 Объявляет — const FWorldPartitionStreamingContext& Context = InContext.IsValid() ? InContext : StackContext;
660 Вызывает check(Context.IsValid())
662 Вложенное определение — FDynamicLoadingRangeScales LoadingRangeScales
667 Операция — ;
670 Перебор — for (const FRuntimePartitionStreamingData* StreamingData : RuntimeNonSpatiallyLoadedDataGridList)
672   Перебор — for (UWorldPartitionRuntimeCell* Cell : StreamingData->NonSpatiallyLoadedCells)
674     Ветка препроцессора — #if WITH_EDITOR
675       Если (!IsCellRelevantFor(Cell->GetClientOnlyVisible()))
677         Переходит к следующей итерации — continue;
679       Ветка препроцессора — #else
680         Вызывает check(IsCellRelevantFor(Cell->GetClientOnlyVisible()))
682     Объявляет — const EDataLayerRuntimeState CellEffectiveWantedState = Cell->GetCellEffectiveWantedState(Context);
683     Если (CellEffectiveWantedState != EDataLayerRuntimeState::Unloaded)
685       Вызывает Func(Cell, (CellEffectiveWantedState == EDataLayerRuntimeState::Loaded) ? EStreamingSourceTargetState::Loaded : EStreamingSourceTargetState::Activated)
691 Перебор — for (const FWorldPartitionStreamingSource& Source : Sources)
694   Объявляет — TArray<FName, TInlineAllocator<8>> TargetGrids;
695   Если (Source.TargetBehavior == EStreamingSourceTargetBehavior::Include)
697     Если (Source.TargetGrids.Num())
699       Записывает в TargetGrids значение Source.TargetGrids.Array()
701     Иначе
703       Вызывает RuntimeSpatiallyLoadedDataGridMap.GenerateKeyArray(TargetGrids)
706   Иначе
706     Если (Source.TargetBehavior == EStreamingSourceTargetBehavior::Exclude)
708       Перебор — for (auto& [GridName, StreamingDataList] : RuntimeSpatiallyLoadedDataGridMap)
710         Если (!Source.TargetGrids.Contains(GridName))
712           Вызывает TargetGrids.Add(GridName)
717   Перебор — for (FName GridName : TargetGrids)
719     Если (const TArray<const FRuntimePartitionStreamingData*>* StreamingDataList = RuntimeSpatiallyLoadedDataGridMap.Find(GridName))
721       Вызывает check(FStreamingSourceShapeHelper::IsSourceAffectingGrid(Source.TargetGrids, Source.TargetBehavior, GridName))
723       Перебор — for (const FRuntimePartitionStreamingData* StreamingData : *StreamingDataList)
725         Вызывает Source.ForEachShape(StreamingData->GetLoadingRange(), false, [this, &Source, StreamingData, &Context, &Func, &LoadingRangeScales](const FSphericalSector& Shape) { auto ForEachIntersectingElementFunc = [this, &Source, &Shape, &Context, &Func](UWorldPartitionRuntimeCell* Cell) { #if WITH_EDITOR if (!IsCellRelevantFor(Cell->GetClientOnlyVisible())) { return; } #else check(IsCellRelevantFor(Cell->GetClientOnlyVisible())); #endif const EDataLayerRuntimeState CellEffectiveWantedState = Cell->GetCellEffectiveWantedState(Context); if (CellEffectiveWantedState != EDataLayerRuntimeState::Unloaded) { Cell->AppendStreamingSourceInfo(Source, Shape, Context); Func(Cell, ((CellEffectiveWantedState == EDataLayerRuntimeState::Loaded) || (Source.TargetState == EStreamingSourceTargetState::Loaded)) ? EStreamingSourceTargetState::Loaded : EStreamingSourceTargetState::Activated); } }; auto ForEachIntersectingElement = [&StreamingData, &Source, &ForEachIntersectingElementFunc, &LoadingRangeScales]<typename ShapeType>(ShapeType& Shape) { float ShapeRadius = Shape.Radius; if (StreamingData->SpatialIndex.IsValid()) { if (Source.bForce2D) { Shape.Radius = ShapeRadius * LoadingRangeScales.Scale2D; StreamingData->SpatialIndexForce2D->ForEachIntersectingElement(Shape, ForEachIntersectingElementFunc); } else { Shape.Radius = ShapeRadius * LoadingRangeScales.Scale3D; StreamingData->SpatialIndex->ForEachIntersectingElement(Shape, ForEachIntersectingElementFunc); } } if (StreamingData->SpatialIndex2D.IsValid()) { Shape.Radius = ShapeRadius * LoadingRangeScales.Scale2D; StreamingData->SpatialIndex2D->ForEachIntersectingElement(Shape, ForEachIntersectingElementFunc); } }; if (Shape.IsSphere()) { FStaticSpatialIndex::FSphere ShapeSphere(Shape.GetCenter(), Shape.GetRadius()); ForEachIntersectingElement(ShapeSphere); } else { FStaticSpatialIndex::FCone ShapeCone(Shape.GetCenter(), Shape.GetAxis(), Shape.GetRadius(), Shape.GetAngle()); ForEachIntersectingElement(ShapeCone); } })
```

<a id="sym-1362683"></a>

## UWorldPartitionRuntimeHashSet::ForEachStreamingCellsSources::__anon3e839d221402

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 726 · function

```
UWorldPartitionRuntimeHashSet::ForEachStreamingCellsSources::__anon3e839d221402(const FSphericalSector& Shape)
```

Лямбда AST · строки 726–779

```
725 Захват лямбды — [this, &Source, StreamingData, &Context, &Func, &LoadingRangeScales]
727 Объявляет — auto ForEachIntersectingElementFunc = [this, &Source, &Shape, &Context, &Func](UWorldPartitionRuntimeCell* Cell) { #if WITH_EDITOR if (!IsCellRelevantFor(Cell->GetClientOnlyVisible())) { return; } #else check(IsCellRelevantFor(Cell->GetClientOnlyVisible())); #endif const EDataLayerRuntimeState CellEffectiveWantedState = Cell->GetCellEffectiveWantedState(Context); if (CellEffectiveWantedState != EDataLayerRuntimeState::Unloaded) { Cell->AppendStreamingSourceInfo(Source, Shape, Context); Func(Cell, ((CellEffectiveWantedState == EDataLayerRuntimeState::Loaded) || (Source.TargetState == EStreamingSourceTargetState::Loaded)) ? EStreamingSourceTargetState::Loaded : EStreamingSourceTargetState::Activated); } };
745 Объявляет — auto ForEachIntersectingElement = [&StreamingData, &Source, &ForEachIntersectingElementFunc, &LoadingRangeScales]<typename ShapeType>(ShapeType& Shape) { float ShapeRadius = Shape.Radius; if (StreamingData->SpatialIndex.IsValid()) { if (Source.bForce2D) { Shape.Radius = ShapeRadius * LoadingRangeScales.Scale2D; StreamingData->SpatialIndexForce2D->ForEachIntersectingElement(Shape, ForEachIntersectingElementFunc); } else { Shape.Radius = ShapeRadius * LoadingRangeScales.Scale3D; StreamingData->SpatialIndex->ForEachIntersectingElement(Shape, ForEachIntersectingElementFunc); } } if (StreamingData->SpatialIndex2D.IsValid()) { Shape.Radius = ShapeRadius * LoadingRangeScales.Scale2D; StreamingData->SpatialIndex2D->ForEachIntersectingElement(Shape, ForEachIntersectingElementFunc); } };
769 Если (Shape.IsSphere())
771   Объявляет — FStaticSpatialIndex::FSphere ShapeSphere(Shape.GetCenter(), Shape.GetRadius());
772   Вызывает ForEachIntersectingElement(ShapeSphere)
774 Иначе
776   Объявляет — FStaticSpatialIndex::FCone ShapeCone(Shape.GetCenter(), Shape.GetAxis(), Shape.GetRadius(), Shape.GetAngle());
777   Вызывает ForEachIntersectingElement(ShapeCone)
```

<a id="sym-1362684"></a>

## UWorldPartitionRuntimeHashSet::ForEachStreamingCellsSources::__anon3e839d221402::__anon3e839d221502

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 728 · function

```
UWorldPartitionRuntimeHashSet::ForEachStreamingCellsSources::__anon3e839d221402::__anon3e839d221502(UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 728–743

```
727 Захват лямбды — [this, &Source, &Shape, &Context, &Func]
729 Ветка препроцессора — #if WITH_EDITOR
730   Если (!IsCellRelevantFor(Cell->GetClientOnlyVisible()))
732     Завершает вызов без значения
734   Ветка препроцессора — #else
735     Вызывает check(IsCellRelevantFor(Cell->GetClientOnlyVisible()))
737 Объявляет — const EDataLayerRuntimeState CellEffectiveWantedState = Cell->GetCellEffectiveWantedState(Context);
738 Если (CellEffectiveWantedState != EDataLayerRuntimeState::Unloaded)
740   Вызывает Cell->AppendStreamingSourceInfo(Source, Shape, Context)
741   Вызывает Func(Cell, ((CellEffectiveWantedState == EDataLayerRuntimeState::Loaded) || (Source.TargetState == EStreamingSourceTargetState::Loaded)) ? EStreamingSourceTargetState::Loaded : EStreamingSourceTargetState::Activated)
```

<a id="sym-1362685"></a>

## UWorldPartitionRuntimeHashSet::SupportsWorldAssetStreaming

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 786 · function

```
bool UWorldPartitionRuntimeHashSet::SupportsWorldAssetStreaming(const FName & InTargetGrid)
```

AST · строки 786–789

```
788 Возвращает ResolveRuntimePartition(InTargetGrid) != nullptr
```

<a id="sym-1362686"></a>

## UWorldPartitionRuntimeHashSet::RegisterWorldAssetStreaming

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 791 · function

```
FGuid UWorldPartitionRuntimeHashSet::RegisterWorldAssetStreaming(const UWorldPartition::FRegisterWorldAssetStreamingParams & InParams)
```

AST · строки 791–930

```
793 Если (!InParams.IsValid())
795   Вызывает UE_LOGF(LogWorldPartition, Error, "RegisterWorldAssetStreaming: Invalid parameters provided.")
796   Возвращает FGuid()
799 Если (WorldAssetStreamingObjects.Contains(InParams.Guid))
801   Вызывает UE_LOGF(LogWorldPartition, Error, "RegisterWorldAssetStreaming: World asset guid '%ls' was already registered.", *InParams.Guid.ToString())
802   Возвращает FGuid()
805 Объявляет — FName RuntimePartitionName;
806 Объявляет — const URuntimePartition* RuntimePartition = ResolveRuntimePartition(InParams.WorldAssetDesc.TargetGrid);
807 Если (!RuntimePartition)
809   Вызывает UE_LOGF(LogWorldPartition, Error, "RegisterWorldAssetStreaming: Unable to resolve TargetGrid '%ls'.", *InParams.WorldAssetDesc.TargetGrid.ToString())
810   Возвращает FGuid()
813 Объявляет — TArray<TPair<const URuntimePartition*, const TSoftObjectPtr<UWorld>>> HLODRuntimePartitions;
814 Перебор — for (const UWorldPartition::FRegisterWorldAssetStreamingParams::FWorldAssetDesc& HLODWorldAssetDesc : InParams.HLODWorldAssetDescs)
816   Если (!HLODWorldAssetDesc.WorldAsset.IsNull() && !HLODWorldAssetDesc.TargetGrid.IsNone())
818     Объявляет — const URuntimePartition* HLODRuntimePartition = ResolveRuntimePartition(HLODWorldAssetDesc.TargetGrid);
819     Если (!HLODRuntimePartition)
821       Вызывает UE_LOGF(LogWorldPartition, Error, "RegisterWorldAssetStreaming: Unable to resolve TargetGridHLOD '%ls'.", *HLODWorldAssetDesc.TargetGrid.ToString())
822       Возвращает FGuid()
824     Иначе
826       Вызывает HLODRuntimePartitions.Add({ HLODRuntimePartition, HLODWorldAssetDesc.WorldAsset })
831 Объявляет — URuntimeHashSetExternalStreamingObject* StreamingObject = CastChecked<URuntimeHashSetExternalStreamingObject>(CreateExternalStreamingObject(URuntimeHashSetExternalStreamingObject::StaticClass(), this, GetTypedOuter<UWorld>()));
832 Если (!StreamingObject)
834   Вызывает UE_LOGF(LogWorldPartition, Error, "RegisterWorldAssetStreaming: Couldn't create ExternalStreamingObject.")
835   Возвращает FGuid()
838 Объявляет — FGuid SourceCellGuid;
840 Объявляет — auto CreateStreamingCell = [&InParams, &SourceCellGuid, StreamingObject, this](const URuntimePartition* TargetPartition, const TSoftObjectPtr<UWorld>& WorldAsset, bool bIsHLODPass) -> bool { check(TargetPartition); bool bClientOnlyVisible = TargetPartition->bClientOnlyVisible; bool bBlockOnSlowStreaming = TargetPartition->bBlockOnSlowStreaming; FRuntimePartitionStreamingData StreamingData; StreamingData.Name = TargetPartition->Name; StreamingData.LoadingRange = TargetPartition->LoadingRange; // Create Cell FName TargetPartitionName = TargetPartition->Name; FGuid InstanceGuid = InParams.Guid; FArchiveMD5 ArMD5; ArMD5 << TargetPartitionName << InstanceGuid; if (GRuntimeHashSetWorldAssetStreamingIncludeHLODFlagInCellHash) { ArMD5 << bIsHLODPass; } const FGuid CellGuid = ArMD5.GetGuidFromHash(); check(CellGuid.IsValid()); if (!bIsHLODPass) { SourceCellGuid = CellGuid; } const FString CellName = FString::Printf(TEXT("InjectedCell_%s"), *CellGuid.ToString()); if (UWorldPartitionRuntimeLevelStreamingCell* RuntimeCell = Cast<UWorldPartitionRuntimeLevelStreamingCell>( CreateRuntimeCell(UWorldPartitionRuntimeLevelStreamingCell::StaticClass(), UWorldPartitionRuntimeCellDataHashSet::StaticClass(), CellName, InParams.CellInstanceSuffix, StreamingObject))) { RuntimeCell->SetClientOnlyVisible(bClientOnlyVisible); RuntimeCell->SetBlockOnSlowLoading(bBlockOnSlowStreaming); RuntimeCell->SetIsHLOD(bIsHLODPass); RuntimeCell->SetGuid(CellGuid); RuntimeCell->SetCellDebugColor(FLinearColor::MakeRandomSeededColor(GetTypeHash(CellName))); if (bIsHLODPass) { RuntimeCell->SetSourceCellGuid(SourceCellGuid); } UWorldPartitionRuntimeCellDataHashSet* RuntimeCellData = CastChecked<UWorldPartitionRuntimeCellDataHashSet>(RuntimeCell->RuntimeCellData); RuntimeCellData->DebugName = CellName + InParams.CellInstanceSuffix; RuntimeCellData->CellBounds = InParams.Bounds; RuntimeCellData->ContentBounds = InParams.Bounds; RuntimeCellData->HierarchicalLevel = MAX_int32; RuntimeCellData->Priority = InParams.Priority; RuntimeCellData->GridName = TargetPartition->Name; RuntimeCellData->bIs2D = false; if (RuntimeCell->CreateAndSetLevelStreaming(WorldAsset, InParams.Transform)) { StreamingData.SpatiallyLoadedCells.Add(RuntimeCell); StreamingObject->RuntimeStreamingData.Emplace(MoveTemp(StreamingData)); } else { UE_LOGF(LogWorldPartition, Error, "Error creating streaming cell %ls for world asset %ls at %ls", *RuntimeCell->GetName(), *WorldAsset.ToString(), *InParams.Transform.ToString()); return false; } } else { UE_LOGF(LogWorldPartition, Error, "Error creating streaming cell %ls for world asset %ls at %ls", *CellName, *WorldAsset.ToString(), *InParams.Transform.ToString()); return false; } return true; };
914 Если (CreateStreamingCell(RuntimePartition, InParams.WorldAssetDesc.WorldAsset, false /* bIsHLODPass */) == false)
916   Возвращает FGuid()
918 Перебор — for (const TPair<const URuntimePartition*, const TSoftObjectPtr<UWorld>>& HLODRuntimePartition : HLODRuntimePartitions)
920   Если (CreateStreamingCell(HLODRuntimePartition.Key, HLODRuntimePartition.Value, true /* bIsHLODPass */) == false)
922     Возвращает FGuid()
926 Вызывает GetOuterUWorldPartition()->InjectExternalStreamingObject(StreamingObject)
927 Вызывает WorldAssetStreamingObjects.Add(InParams.Guid, StreamingObject)
929 Возвращает InParams.Guid
```

<a id="sym-1362687"></a>

## UWorldPartitionRuntimeHashSet::RegisterWorldAssetStreaming::__anon3e839d221602

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 841 · function

```
bool UWorldPartitionRuntimeHashSet::RegisterWorldAssetStreaming::__anon3e839d221602(const URuntimePartition* TargetPartition, const TSoftObjectPtr<UWorld>& WorldAsset, bool bIsHLODPass)
```

Лямбда AST · строки 841–912

```
840 Захват лямбды — [&InParams, &SourceCellGuid, StreamingObject, this]
842 Вызывает check(TargetPartition)
844 Объявляет — bool bClientOnlyVisible = TargetPartition->bClientOnlyVisible;
845 Объявляет — bool bBlockOnSlowStreaming = TargetPartition->bBlockOnSlowStreaming;
847 Объявляет — FRuntimePartitionStreamingData StreamingData;
848 Записывает в StreamingData.Name значение TargetPartition->Name
849 Записывает в StreamingData.LoadingRange значение TargetPartition->LoadingRange
852 Объявляет — FName TargetPartitionName = TargetPartition->Name;
853 Объявляет — FGuid InstanceGuid = InParams.Guid;
855 Объявляет — FArchiveMD5 ArMD5;
856 Операция — ArMD5 << TargetPartitionName << InstanceGuid
857 Если (GRuntimeHashSetWorldAssetStreamingIncludeHLODFlagInCellHash)
859   Операция — ArMD5 << bIsHLODPass
862 Объявляет — const FGuid CellGuid = ArMD5.GetGuidFromHash();
863 Вызывает check(CellGuid.IsValid())
864 Если (!bIsHLODPass)
866   Записывает в SourceCellGuid значение CellGuid
869 Объявляет — const FString CellName = FString::Printf(TEXT("InjectedCell_%s"), *CellGuid.ToString());
871 Если (UWorldPartitionRuntimeLevelStreamingCell* RuntimeCell = Cast<UWorldPartitionRuntimeLevelStreamingCell>( CreateRuntimeCell(UWorldPartitionRuntimeLevelStreamingCell::StaticClass(), UWorldPartitionRuntimeCellDataHashSet::StaticClass(), CellName, InParams.CellInstanceSuffix, StreamingObject)))
874   Вызывает RuntimeCell->SetClientOnlyVisible(bClientOnlyVisible)
875   Вызывает RuntimeCell->SetBlockOnSlowLoading(bBlockOnSlowStreaming)
876   Вызывает RuntimeCell->SetIsHLOD(bIsHLODPass)
877   Вызывает RuntimeCell->SetGuid(CellGuid)
878   Вызывает RuntimeCell->SetCellDebugColor(FLinearColor::MakeRandomSeededColor(GetTypeHash(CellName)))
880   Если (bIsHLODPass)
882     Вызывает RuntimeCell->SetSourceCellGuid(SourceCellGuid)
885   Объявляет — UWorldPartitionRuntimeCellDataHashSet* RuntimeCellData = CastChecked<UWorldPartitionRuntimeCellDataHashSet>(RuntimeCell->RuntimeCellData);
886   Записывает в RuntimeCellData->DebugName значение CellName + InParams.CellInstanceSuffix
887   Записывает в RuntimeCellData->CellBounds значение InParams.Bounds
888   Записывает в RuntimeCellData->ContentBounds значение InParams.Bounds
889   Записывает в RuntimeCellData->HierarchicalLevel значение MAX_int32
890   Записывает в RuntimeCellData->Priority значение InParams.Priority
891   Записывает в RuntimeCellData->GridName значение TargetPartition->Name
892   Записывает в RuntimeCellData->bIs2D значение false
894   Если (RuntimeCell->CreateAndSetLevelStreaming(WorldAsset, InParams.Transform))
896     Вызывает StreamingData.SpatiallyLoadedCells.Add(RuntimeCell)
897     Вызывает StreamingObject->RuntimeStreamingData.Emplace(MoveTemp(StreamingData))
899   Иначе
901     Вызывает UE_LOGF(LogWorldPartition, Error, "Error creating streaming cell %ls for world asset %ls at %ls", *RuntimeCell->GetName(), *WorldAsset.ToString(), *InParams.Transform.ToString())
902     Возвращает false
905 Иначе
907   Вызывает UE_LOGF(LogWorldPartition, Error, "Error creating streaming cell %ls for world asset %ls at %ls", *CellName, *WorldAsset.ToString(), *InParams.Transform.ToString())
908   Возвращает false
911 Возвращает true
```

<a id="sym-1362688"></a>

## UWorldPartitionRuntimeHashSet::UnregisterWorldAssetStreaming

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 932 · function

```
bool UWorldPartitionRuntimeHashSet::UnregisterWorldAssetStreaming(const FGuid & InWorldAssetStreamingGuid)
```

AST · строки 932–969

```
934 Если (TObjectPtr<URuntimeHashSetExternalStreamingObject>* StreamingObject = WorldAssetStreamingObjects.Find(InWorldAssetStreamingGuid))
939   Объявляет — auto TrashExternalStreamingData = [](URuntimeHashSetExternalStreamingObject* InStreamingObject) { InStreamingObject->ForEachStreamingCells([](UWorldPartitionRuntimeCell& Cell) { UWorldPartitionRuntimeLevelStreamingCell* InjectedCell = Cast<UWorldPartitionRuntimeLevelStreamingCell>(&Cell); if (UWorldPartitionLevelStreamingDynamic* LevelStreaming = InjectedCell ? InjectedCell->GetLevelStreaming() : nullptr) { TrashObject(LevelStreaming); // Make sure to flag this streaming level to be unloaded and removed as we don't want any future RequestLevel // of a newly created streaming level of the same WorldAsset to fail. LevelStreaming->SetIsRequestingUnloadAndRemoval(true); } }); TrashObject(InStreamingObject); };
956   Если (IsValid(*StreamingObject))
958     Если (IsValid(GetOuterUWorldPartition()))
960       Вызывает GetOuterUWorldPartition()->RemoveExternalStreamingObject(*StreamingObject)
962     Вызывает TrashExternalStreamingData(*StreamingObject)
964   Вызывает WorldAssetStreamingObjects.Remove(InWorldAssetStreamingGuid)
965   Возвращает true
968 Возвращает false
```

<a id="sym-1362689"></a>

## UWorldPartitionRuntimeHashSet::UnregisterWorldAssetStreaming::__anon3e839d221702

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 940 · function

```
UWorldPartitionRuntimeHashSet::UnregisterWorldAssetStreaming::__anon3e839d221702(URuntimeHashSetExternalStreamingObject* InStreamingObject)
```

Лямбда AST · строки 940–954

```
939 Захват лямбды — []
941 Вызывает InStreamingObject->ForEachStreamingCells([](UWorldPartitionRuntimeCell& Cell) { UWorldPartitionRuntimeLevelStreamingCell* InjectedCell = Cast<UWorldPartitionRuntimeLevelStreamingCell>(&Cell); if (UWorldPartitionLevelStreamingDynamic* LevelStreaming = InjectedCell ? InjectedCell->GetLevelStreaming() : nullptr) { TrashObject(LevelStreaming); // Make sure to flag this streaming level to be unloaded and removed as we don't want any future RequestLevel // of a newly created streaming level of the same WorldAsset to fail. LevelStreaming->SetIsRequestingUnloadAndRemoval(true); } })
953 Вызывает TrashObject(InStreamingObject)
```

<a id="sym-1362690"></a>

## UWorldPartitionRuntimeHashSet::UnregisterWorldAssetStreaming::__anon3e839d221702::__anon3e839d221802

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 942 · function

```
UWorldPartitionRuntimeHashSet::UnregisterWorldAssetStreaming::__anon3e839d221702::__anon3e839d221802(UWorldPartitionRuntimeCell& Cell)
```

Лямбда AST · строки 942–951

```
941 Захват лямбды — []
943 Объявляет — UWorldPartitionRuntimeLevelStreamingCell* InjectedCell = Cast<UWorldPartitionRuntimeLevelStreamingCell>(&Cell);
944 Если (UWorldPartitionLevelStreamingDynamic* LevelStreaming = InjectedCell ? InjectedCell->GetLevelStreaming() : nullptr)
946   Вызывает TrashObject(LevelStreaming)
949   Вызывает LevelStreaming->SetIsRequestingUnloadAndRemoval(true)
```

<a id="sym-1362691"></a>

## UWorldPartitionRuntimeHashSet::GetWorldAssetStreamingCells

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 971 · function

```
TArray<UWorldPartitionRuntimeCell * > UWorldPartitionRuntimeHashSet::GetWorldAssetStreamingCells(const FGuid & InWorldAssetStreamingGuid)
```

AST · строки 971–979

```
973 Объявляет — TArray<UWorldPartitionRuntimeCell*> Result;
974 Если (TObjectPtr<URuntimeHashSetExternalStreamingObject>* StreamingObject = WorldAssetStreamingObjects.Find(InWorldAssetStreamingGuid))
976   Вызывает (*StreamingObject)->ForEachStreamingCells([&Result](UWorldPartitionRuntimeCell& Cell) { Result.Add(&Cell); })
978 Возвращает Result
```

<a id="sym-1362692"></a>

## UWorldPartitionRuntimeHashSet::GetWorldAssetStreamingCells::__anon3e839d221902

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 976 · function

```
UWorldPartitionRuntimeHashSet::GetWorldAssetStreamingCells::__anon3e839d221902(UWorldPartitionRuntimeCell& Cell)
```

Лямбда AST · строки 976–976

```
976 Захват лямбды — [&Result]
976 Вызывает Result.Add(&Cell)
```

<a id="sym-1362693"></a>

## UWorldPartitionRuntimeHashSet::PostEditChangeChainProperty

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 982 · function

```
void UWorldPartitionRuntimeHashSet::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 982–1154

```
984 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
986 Объявляет — static FName NAME_RuntimePartitions("RuntimePartitions");
987 Объявляет — static FName NAME_HLODSetups("HLODSetups");
988 Объявляет — static FName NAME_HLODLayers("HLODLayers");
990 Объявляет — FName PropertyName = PropertyChangedEvent.GetPropertyName();
991 Объявляет — FName MemberPropertyName = PropertyChangedEvent.GetMemberPropertyName();
992 Объявляет — FName ActiveMemberNodeName = NAME_None;
993 Объявляет — FName ActiveNodeName = NAME_None;
994 Объявляет — EPropertyChangeType::Type ChangeType = PropertyChangedEvent.ChangeType;
996 Если (PropertyChangedEvent.PropertyChain.GetActiveMemberNode())
998   Записывает в ActiveMemberNodeName значение PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()->GetFName()
1001 Если (PropertyChangedEvent.PropertyChain.GetActiveNode())
1003   Записывает в ActiveNodeName значение PropertyChangedEvent.PropertyChain.GetActiveNode()->GetValue()->GetFName()
1006 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FRuntimePartitionDesc, Name))
1008   Объявляет — int32 RuntimePartitionIndex = PropertyChangedEvent.GetArrayIndex(NAME_RuntimePartitions.ToString());
1009   Вызывает check(RuntimePartitions.IsValidIndex(RuntimePartitionIndex))
1011   Объявляет — FRuntimePartitionDesc& RuntimePartitionDesc = RuntimePartitions[RuntimePartitionIndex];
1013   Объявляет — int32 HLODSetupsIndex = PropertyChangedEvent.GetArrayIndex(NAME_HLODSetups.ToString());
1014   Если (RuntimePartitionDesc.HLODSetups.IsValidIndex(HLODSetupsIndex))
1016     Объявляет — FRuntimePartitionHLODSetup& RuntimePartitionHLODSetup = RuntimePartitionDesc.HLODSetups[HLODSetupsIndex];
1019     Объявляет — auto FindUniqueHLODName = [this, &RuntimePartitionDesc](FName TestedName, int32 SkipIndex)->FName { bool FoundDuplicate; do { FoundDuplicate = false; for (int32 CurHLODSetupsIndex = 0; CurHLODSetupsIndex < RuntimePartitionDesc.HLODSetups.Num(); CurHLODSetupsIndex++) { if (CurHLODSetupsIndex != SkipIndex) { if (TestedName == RuntimePartitionDesc.HLODSetups[CurHLODSetupsIndex].Name) { FoundDuplicate = true; TestedName.SetNumber(TestedName.GetNumber() + 1); break; } } } } while (FoundDuplicate); return TestedName; };
1041     Записывает в RuntimePartitionHLODSetup.Name значение FindUniqueHLODName(RuntimePartitionHLODSetup.Name, HLODSetupsIndex)
1042     Записывает в RuntimePartitionHLODSetup.PartitionLayer->Name значение RuntimePartitionHLODSetup.Name
1043     Записывает в RuntimePartitionHLODSetup.RowDisplayName значение RuntimePartitionHLODSetup.PartitionLayer->Name
1045   Иначе
1048     Объявляет — auto FindUniquePartitionName = [this](FName TestedName, int32 SkipIndex)->FName { bool FoundDuplicate; do { FoundDuplicate = false; for (int32 CurRuntimePartitionIndex = 0; CurRuntimePartitionIndex < RuntimePartitions.Num(); CurRuntimePartitionIndex++) { if (CurRuntimePartitionIndex != SkipIndex) { if (TestedName == RuntimePartitions[CurRuntimePartitionIndex].Name) { FoundDuplicate = true; TestedName.SetNumber(TestedName.GetNumber() + 1); break; } } } } while (FoundDuplicate); return TestedName; };
1070     Записывает в RuntimePartitionDesc.Name значение FindUniquePartitionName(RuntimePartitionDesc.Name, RuntimePartitionIndex)
1071     Записывает в RuntimePartitionDesc.MainLayer->Name значение RuntimePartitionDesc.Name
1074 Иначе
1074   Если (PropertyName == NAME_HLODSetups)
1076     Объявляет — int32 RuntimePartitionIndex = PropertyChangedEvent.GetArrayIndex(NAME_RuntimePartitions.ToString());
1077     Если (RuntimePartitions.IsValidIndex(RuntimePartitionIndex))
1079       Объявляет — FRuntimePartitionDesc& RuntimePartitionDesc = RuntimePartitions[RuntimePartitionIndex];
1081       Объявляет — int32 HLODSetupsIndex = PropertyChangedEvent.GetArrayIndex(NAME_HLODSetups.ToString());
1082       Если (RuntimePartitionDesc.HLODSetups.IsValidIndex(HLODSetupsIndex))
1084         Объявляет — FRuntimePartitionHLODSetup& RuntimePartitionHLODSetup = RuntimePartitionDesc.HLODSetups[HLODSetupsIndex];
1085         Объявляет — URuntimePartition* ParentRuntimePartition = RuntimePartitionDesc.GetFirstSpatiallyLoadedHLODPartitionAncestor(HLODSetupsIndex);
1086         Записывает в RuntimePartitionHLODSetup.Name значение *FString::Printf(TEXT("HLOD_%d"), HLODSetupsIndex)
1087         Записывает в RuntimePartitionHLODSetup.PartitionLayer значение ParentRuntimePartition->CreateHLODRuntimePartition(HLODSetupsIndex)
1088         Записывает в RuntimePartitionHLODSetup.PartitionLayer->Name значение RuntimePartitionHLODSetup.Name
1091       Вызывает FixupHLODSetup(RuntimePartitionDesc)
1094   Иначе
1094     Если (PropertyName == NAME_HLODLayers)
1096       Объявляет — int32 RuntimePartitionIndex = PropertyChangedEvent.GetArrayIndex(NAME_RuntimePartitions.ToString());
1097       Если (RuntimePartitions.IsValidIndex(RuntimePartitionIndex))
1099         Объявляет — FRuntimePartitionDesc& RuntimePartitionDesc = RuntimePartitions[RuntimePartitionIndex];
1101         Объявляет — int32 HLODSetupsIndex = PropertyChangedEvent.GetArrayIndex(NAME_HLODSetups.ToString());
1102         Если (RuntimePartitionDesc.HLODSetups.IsValidIndex(HLODSetupsIndex))
1104           Объявляет — FRuntimePartitionHLODSetup& RuntimePartitionHLODSetup = RuntimePartitionDesc.HLODSetups[HLODSetupsIndex];
1106           Объявляет — int32 HLODLayersIndex = PropertyChangedEvent.GetArrayIndex(NAME_HLODLayers.ToString());
1107           Если (RuntimePartitionHLODSetup.HLODLayers.IsValidIndex(HLODLayersIndex))
1109             Объявляет — const UHLODLayer* HLODLayer = RuntimePartitionHLODSetup.HLODLayers[HLODLayersIndex];
1112             Цикл — for (int32 CurrentHLODSetupsIndex = 0; CurrentHLODSetupsIndex < RuntimePartitionDesc.HLODSetups.Num(); CurrentHLODSetupsIndex++)
1114               Объявляет — FRuntimePartitionHLODSetup& CurrentRuntimePartitionHLODSetup = RuntimePartitionDesc.HLODSetups[CurrentHLODSetupsIndex];
1115               Цикл — for (int32 CurrentHLODLayerIndex = 0; CurrentHLODLayerIndex < CurrentRuntimePartitionHLODSetup.HLODLayers.Num(); CurrentHLODLayerIndex++)
1117                 Объявляет — const UHLODLayer* CurrentHLODLayer = CurrentRuntimePartitionHLODSetup.HLODLayers[CurrentHLODLayerIndex];
1118                 Если (((CurrentHLODSetupsIndex != HLODSetupsIndex) || (CurrentHLODLayerIndex != HLODLayersIndex)) && (CurrentHLODLayer == HLODLayer))
1120                   Вызывает CurrentRuntimePartitionHLODSetup.HLODLayers.RemoveAt(CurrentHLODLayerIndex--)
1121                   Выходит из ближайшего цикла или switch — break;
1129     Иначе
1129       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FRuntimePartitionDesc, MainLayer))
1131         Объявляет — int32 RuntimePartitionIndex = PropertyChangedEvent.GetArrayIndex(NAME_RuntimePartitions.ToString());
1132         Вызывает check(RuntimePartitions.IsValidIndex(RuntimePartitionIndex))
1134         Объявляет — FRuntimePartitionDesc& RuntimePartitionDesc = RuntimePartitions[RuntimePartitionIndex];
1136         Вызывает FixupHLODSetup(RuntimePartitionDesc)
1138         Перебор — for (const FRuntimePartitionHLODSetup& HLODSetup : RuntimePartitionDesc.HLODSetups)
1140           Если (HLODSetup.PartitionLayer)
1142             Вызывает HLODSetup.PartitionLayer->UpdateHLODRuntimePartitionFrom(RuntimePartitionDesc.MainLayer)
1146       Иначе
1146         Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWorldPartitionRuntimeHashSet, RuntimePartitions))
1148           Если (RuntimePartitions.IsEmpty())
1151             Вызывает SetDefaultValues()
```

<a id="sym-1362694"></a>

## UWorldPartitionRuntimeHashSet::PostEditChangeChainProperty::__anon3e839d221a02

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1020 · function

```
FName UWorldPartitionRuntimeHashSet::PostEditChangeChainProperty::__anon3e839d221a02(FName TestedName, int32 SkipIndex)
```

Лямбда AST · строки 1020–1039

```
1019 Захват лямбды — [this, &RuntimePartitionDesc]
1021 Объявляет — bool FoundDuplicate;
1022 Тело цикла — do
1024   Записывает в FoundDuplicate значение false
1025   Цикл — for (int32 CurHLODSetupsIndex = 0; CurHLODSetupsIndex < RuntimePartitionDesc.HLODSetups.Num(); CurHLODSetupsIndex++)
1027     Если (CurHLODSetupsIndex != SkipIndex)
1029       Если (TestedName == RuntimePartitionDesc.HLODSetups[CurHLODSetupsIndex].Name)
1031         Записывает в FoundDuplicate значение true
1032         Вызывает TestedName.SetNumber(TestedName.GetNumber() + 1)
1033         Выходит из ближайшего цикла или switch — break;
1022 Условие продолжения — (FoundDuplicate)
1038 Возвращает TestedName
```

<a id="sym-1362695"></a>

## UWorldPartitionRuntimeHashSet::PostEditChangeChainProperty::__anon3e839d221b02

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1049 · function

```
FName UWorldPartitionRuntimeHashSet::PostEditChangeChainProperty::__anon3e839d221b02(FName TestedName, int32 SkipIndex)
```

Лямбда AST · строки 1049–1068

```
1048 Захват лямбды — [this]
1050 Объявляет — bool FoundDuplicate;
1051 Тело цикла — do
1053   Записывает в FoundDuplicate значение false
1054   Цикл — for (int32 CurRuntimePartitionIndex = 0; CurRuntimePartitionIndex < RuntimePartitions.Num(); CurRuntimePartitionIndex++)
1056     Если (CurRuntimePartitionIndex != SkipIndex)
1058       Если (TestedName == RuntimePartitions[CurRuntimePartitionIndex].Name)
1060         Записывает в FoundDuplicate значение true
1061         Вызывает TestedName.SetNumber(TestedName.GetNumber() + 1)
1062         Выходит из ближайшего цикла или switch — break;
1051 Условие продолжения — (FoundDuplicate)
1067 Возвращает TestedName
```

<a id="sym-1362696"></a>

## UWorldPartitionRuntimeHashSet::PostDuplicate

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1156 · function

```
void UWorldPartitionRuntimeHashSet::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 1156–1167

```
1158 Вызывает Super::PostDuplicate(DuplicateMode)
1162 Если (DuplicateMode == EDuplicateMode::PIE)
1164   Вызывает ForEachStreamingData([this](const FRuntimePartitionStreamingData& StreamingData) { StreamingData.CreatePartitionsSpatialIndex(); return true; })
1165   Вызывает UpdateRuntimeDataGridMap()
```

<a id="sym-1362697"></a>

## UWorldPartitionRuntimeHashSet::PostDuplicate::__anon3e839d221c02

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1164 · function

```
UWorldPartitionRuntimeHashSet::PostDuplicate::__anon3e839d221c02(const FRuntimePartitionStreamingData& StreamingData)
```

Лямбда AST · строки 1164–1164

```
1164 Захват лямбды — [this]
1164 Вызывает StreamingData.CreatePartitionsSpatialIndex()
1164 Возвращает true
```

<a id="sym-1362698"></a>

## UWorldPartitionRuntimeHashSet::PostLoad

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1169 · function

```
void UWorldPartitionRuntimeHashSet::PostLoad()
```

AST · строки 1169–1184

```
1171 Вызывает Super::PostLoad()
1174 Перебор — for (FRuntimePartitionDesc& RuntimePartition : RuntimePartitions)
1176   Вызывает FixupHLODSetup(RuntimePartition)
1180 Если (GetLinker())
1182   Вызывает FlushStreamingContent()
```

<a id="sym-1362699"></a>

## UWorldPartitionRuntimeHashSet::FixupHLODSetup

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1186 · function

```
void UWorldPartitionRuntimeHashSet::FixupHLODSetup(FRuntimePartitionDesc & RuntimePartition)
```

AST · строки 1186–1250

```
1188 Если (RuntimePartition.MainLayer)
1193   Объявляет — auto HLODPartitionMustBeLoadedOnServer = [](const FRuntimePartitionHLODSetup& HLODSetup) -> bool { return Algo::AnyOf(HLODSetup.HLODLayers, [](const UHLODLayer* HLODLayer) { return HLODLayer && HLODLayer->MustBeLoadedOnServer(); }); };
1201   Объявляет — TArray<TObjectPtr<const UHLODLayer>> PersistentHLODLayers;
1203   Цикл — for (int32 HLODSetupIndex = 0; HLODSetupIndex < RuntimePartition.HLODSetups.Num(); )
1205     Объявляет — FRuntimePartitionHLODSetup& HLODSetup = RuntimePartition.HLODSetups[HLODSetupIndex];
1207     Если (!HLODSetup.bIsSpatiallyLoaded)
1209       Вызывает PersistentHLODLayers.Append(HLODSetup.HLODLayers)
1210       Вызывает RuntimePartition.HLODSetups.RemoveAt(HLODSetupIndex)
1211       Переходит к следующей итерации — continue;
1214     Если (HLODSetup.PartitionLayer)
1217       Если (HLODSetup.PartitionLayer->GetClass() != RuntimePartition.MainLayer->GetClass())
1219         Объявляет — URuntimePartition* ParentRuntimePartition = RuntimePartition.GetFirstSpatiallyLoadedHLODPartitionAncestor(HLODSetupIndex);
1220         Записывает в HLODSetup.PartitionLayer значение ParentRuntimePartition->CreateHLODRuntimePartition(HLODSetupIndex)
1221         Записывает в HLODSetup.PartitionLayer->Name значение HLODSetup.Name
1225       Записывает в HLODSetup.RowDisplayName значение HLODSetup.Name
1228       Вызывает HLODSetup.PartitionLayer->UpdateHLODRuntimePartitionFrom(RuntimePartition.MainLayer)
1231       Записывает в HLODSetup.PartitionLayer->bClientOnlyVisible значение !HLODPartitionMustBeLoadedOnServer(HLODSetup)
1234     Операция — HLODSetupIndex++
1237   Если (IWorldPartitionEditorModule::Get().GetRequireExplicitHLODLayerPartitionAssignation())
1239     Объявляет — FRuntimePartitionHLODSetup& PersistentHLODSetup = RuntimePartition.HLODSetups.Emplace_GetRef();
1240     Записывает в PersistentHLODSetup.PartitionLayer значение NewObject<URuntimePartitionPersistent>(this, NAME_None)
1241     Записывает в PersistentHLODSetup.PartitionLayer->LoadingRange значение 0
1242     Записывает в PersistentHLODSetup.PartitionLayer->Name значение NAME_None
1243     Записывает в PersistentHLODSetup.Name значение NAME_None
1244     Записывает в PersistentHLODSetup.RowDisplayName значение "Non-Spatially Loaded HLODs"
1245     Записывает в PersistentHLODSetup.HLODLayers значение MoveTemp(PersistentHLODLayers)
1246     Записывает в PersistentHLODSetup.bIsSpatiallyLoaded значение false
1247     Записывает в PersistentHLODSetup.PartitionLayer->bClientOnlyVisible значение !HLODPartitionMustBeLoadedOnServer(PersistentHLODSetup)
```

<a id="sym-1362700"></a>

## UWorldPartitionRuntimeHashSet::FixupHLODSetup::__anon3e839d221d02

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1194 · function

```
bool UWorldPartitionRuntimeHashSet::FixupHLODSetup::__anon3e839d221d02(const FRuntimePartitionHLODSetup& HLODSetup)
```

Лямбда AST · строки 1194–1199

```
1193 Захват лямбды — []
1195 Возвращает Algo::AnyOf(HLODSetup.HLODLayers, [](const UHLODLayer* HLODLayer) { return HLODLayer && HLODLayer->MustBeLoadedOnServer(); })
```

<a id="sym-1362701"></a>

## UWorldPartitionRuntimeHashSet::FixupHLODSetup::__anon3e839d221d02::__anon3e839d221e02

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1196 · function

```
UWorldPartitionRuntimeHashSet::FixupHLODSetup::__anon3e839d221d02::__anon3e839d221e02(const UHLODLayer* HLODLayer)
```

Лямбда AST · строки 1196–1198

```
1195 Захват лямбды — []
1197 Возвращает HLODLayer && HLODLayer->MustBeLoadedOnServer()
```

<a id="sym-1362702"></a>

## UWorldPartitionRuntimeHashSet::ForEachHLODLayer

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1252 · function

```
void UWorldPartitionRuntimeHashSet::ForEachHLODLayer(TFunctionRef<bool (FName,FName,int32)> Func) const
```

AST · строки 1252–1267

```
1254 Перебор — for (const FRuntimePartitionDesc& RuntimePartition : RuntimePartitions)
1256   Если (RuntimePartition.MainLayer)
1258     Цикл — for (int32 HLODSetupIndex = 0; HLODSetupIndex < RuntimePartition.HLODSetups.Num(); HLODSetupIndex++)
1260       Если (!Func(RuntimePartition.Name, RuntimePartition.HLODSetups[HLODSetupIndex].Name, HLODSetupIndex))
1262         Завершает вызов без значения
```

<a id="sym-1362703"></a>

## UWorldPartitionRuntimeHashSet::ComputeHLODHierarchyDepth

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1269 · function

```
int32 UWorldPartitionRuntimeHashSet::ComputeHLODHierarchyDepth() const
```

AST · строки 1269–1294

```
1271 Объявляет — int32 MaxHLODDepth = 0;
1272 Перебор — for (const FRuntimePartitionDesc& RuntimePartition : RuntimePartitions)
1274   Если (RuntimePartition.MainLayer)
1276     Перебор — for (const FRuntimePartitionHLODSetup& HLODSetup : RuntimePartition.HLODSetups)
1278       Перебор — for (const TObjectPtr<const UHLODLayer>& HLODLayer : HLODSetup.HLODLayers)
1280         Объявляет — const UHLODLayer* CurrentHLODLayer = HLODLayer;
1281         Объявляет — int32 CurrentHLODDepth = 0;
1282         Цикл с условием — while (CurrentHLODLayer)
1284           Операция — CurrentHLODDepth++
1285           Записывает в CurrentHLODLayer значение CurrentHLODLayer->GetParentLayer()
1287         Записывает в MaxHLODDepth значение FMath::Max(MaxHLODDepth, CurrentHLODDepth)
1293 Возвращает MaxHLODDepth
```

<a id="sym-1362704"></a>

## UWorldPartitionRuntimeHashSet::ResolveRuntimeGridNameForHLODLayer

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1296 · function

```
FName UWorldPartitionRuntimeHashSet::ResolveRuntimeGridNameForHLODLayer(FName RuntimeGrid,const FSoftObjectPath & HLODLayerPath) const
```

AST · строки 1296–1308

```
1298 Если (const URuntimePartition* RuntimePartition = ResolveRuntimePartitionForHLODLayer(RuntimeGrid, HLODLayerPath))
1300   Если (!RuntimePartition->SupportsHLODs())
1302     Возвращает NAME_None
1305   Возвращает FName(RuntimeGrid.ToString() + TEXT(":") + RuntimePartition->Name.ToString())
1307 Возвращает NAME_None
```

<a id="sym-1362705"></a>

## UWorldPartitionRuntimeHashSet::CopyGridSetupFrom

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1310 · function

```
bool UWorldPartitionRuntimeHashSet::CopyGridSetupFrom(const UWorldPartitionRuntimeHash * Other)
```

AST · строки 1310–1333

```
1312 Если (const UWorldPartitionRuntimeHashSet* OtherHashSet = Cast<UWorldPartitionRuntimeHashSet>(Other))
1314   Вызывает RuntimePartitions.Empty()
1316   Перебор — for (const FRuntimePartitionDesc& SourcePartitionDesc : OtherHashSet->RuntimePartitions)
1318     Объявляет — FRuntimePartitionDesc& PartitionDesc = RuntimePartitions.AddDefaulted_GetRef();
1319     Записывает в PartitionDesc.Name значение SourcePartitionDesc.Name
1320     Записывает в PartitionDesc.MainLayer значение DuplicateObject<URuntimePartition>(SourcePartitionDesc.MainLayer, this)
1322     Перебор — for (const FRuntimePartitionHLODSetup& SourceHLODSetup : SourcePartitionDesc.HLODSetups)
1324       Объявляет — FRuntimePartitionHLODSetup& HLODSetup = PartitionDesc.HLODSetups.AddDefaulted_GetRef();
1325       Записывает в HLODSetup.Name значение SourceHLODSetup.Name
1326       Записывает в HLODSetup.HLODLayers значение SourceHLODSetup.HLODLayers
1327       Записывает в HLODSetup.PartitionLayer значение DuplicateObject<URuntimePartition>(SourceHLODSetup.PartitionLayer, this)
1330   Возвращает true
1332 Возвращает false
```

<a id="sym-1362706"></a>

## UWorldPartitionRuntimeHashSet::GetCellUniqueId

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1335 · function

```
UWorldPartitionRuntimeHashSet::FCellUniqueId UWorldPartitionRuntimeHashSet::GetCellUniqueId(const URuntimePartition::FCellDescInstance & InCellDescInstance) const
```

AST · строки 1335–1397

```
1337 Объявляет — FCellUniqueId CellUniqueId;
1338 Объявляет — FName CellNameID = InCellDescInstance.Name;
1339 Объявляет — FDataLayersID DataLayersID(InCellDescInstance.DataLayerInstances);
1340 Объявляет — FGuid ContentBundleID(InCellDescInstance.ContentBundleID);
1344 Объявляет — UWorld* OuterWorld = GetTypedOuter<UWorld>();
1345 Вызывает check(OuterWorld)
1347 Объявляет — FString WorldName = FPackageName::GetShortName(OuterWorld->GetPackage());
1349 Если (!IsRunningCookCommandlet() && OuterWorld->IsGameWorld())
1351   Объявляет — FString SourceWorldPath;
1352   Объявляет — FString InstancedWorldPath;
1353   Если (OuterWorld->GetSoftObjectPathMapping(SourceWorldPath, InstancedWorldPath))
1355     Объявляет — const FTopLevelAssetPath SourceAssetPath(SourceWorldPath);
1356     Записывает в WorldName значение FPackageName::GetShortName(SourceAssetPath.GetPackageName())
1358     Записывает в InstancedWorldPath значение UWorld::RemovePIEPrefix(InstancedWorldPath)
1360     Объявляет — const FString SourcePackageName = SourceAssetPath.GetPackageName().ToString();
1361     Объявляет — const FTopLevelAssetPath InstanceAssetPath(InstancedWorldPath);
1362     Объявляет — const FString InstancePackageName = InstanceAssetPath.GetPackageName().ToString();
1364     Если (int32 Index = InstancePackageName.Find(SourcePackageName); Index != INDEX_NONE)
1366       Записывает в CellUniqueId.InstanceSuffix значение InstancePackageName.Mid(Index + SourcePackageName.Len())
1371 Объявляет — TStringBuilder<128> CellNameBuilder;
1372 Вызывает CellNameBuilder.Appendf(TEXT("%s_%s"), *WorldName, *CellNameID.ToString())
1374 Если (DataLayersID.GetHash())
1376   Вызывает CellNameBuilder.Appendf(TEXT("_d%X"), DataLayersID.GetHash())
1379 Если (ContentBundleID.IsValid())
1381   Вызывает CellNameBuilder.Appendf(TEXT("_c%s"), *UContentBundleDescriptor::GetContentBundleCompactString(ContentBundleID))
1384 Записывает в CellUniqueId.Name значение CellNameBuilder.ToString()
1389 Объявляет — FArchiveMD5 ArMD5;
1390 Операция — ArMD5 << CellNameID << DataLayersID << ContentBundleID
1391 Вызывает InCellDescInstance.SourcePartition->AppendCellGuid(ArMD5)
1392 Записывает в CellUniqueId.Guid значение ArMD5.GetGuidFromHash()
1393 Вызывает check(CellUniqueId.Guid.IsValid())
1396 Возвращает CellUniqueId
```

<a id="sym-1362707"></a>

## UWorldPartitionRuntimeHashSet::ForEachStreamingData

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1400 · function

```
void UWorldPartitionRuntimeHashSet::ForEachStreamingData(TFunctionRef<bool (const FRuntimePartitionStreamingData &)> Func) const
```

AST · строки 1400–1425

```
1402 Перебор — for (const FRuntimePartitionStreamingData& StreamingData : RuntimeStreamingData)
1404   Если (!Func(StreamingData))
1406     Завершает вызов без значения
1410 Перебор — for (const TWeakObjectPtr<URuntimeHashExternalStreamingObjectBase>& InjectedExternalStreamingObject : InjectedExternalStreamingObjects)
1412   Если (InjectedExternalStreamingObject.IsValid())
1414     Объявляет — URuntimeHashSetExternalStreamingObject* ExternalStreamingObject = CastChecked<URuntimeHashSetExternalStreamingObject>(InjectedExternalStreamingObject.Get());
1416     Перебор — for (const FRuntimePartitionStreamingData& StreamingData : ExternalStreamingObject->RuntimeStreamingData)
1418       Если (!Func(StreamingData))
1420         Завершает вызов без значения
```

<a id="sym-1362708"></a>

## UWorldPartitionRuntimeHashSet::RemoveIrrelevantCells

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1427 · function

```
void UWorldPartitionRuntimeHashSet::RemoveIrrelevantCells(FRuntimePartitionStreamingData & StreamingData)
```

AST · строки 1427–1437

```
1429 Объявляет — const int32 PreviousSpatialCellCount = StreamingData.SpatiallyLoadedCells.Num();
1431 Вызывает StreamingData.SpatiallyLoadedCells.SetNum(Algo::RemoveIf(StreamingData.SpatiallyLoadedCells, [this](UWorldPartitionRuntimeCell* Cell) { return !IsCellRelevantFor(Cell->GetClientOnlyVisible()); }))
1432 Вызывает StreamingData.NonSpatiallyLoadedCells.SetNum(Algo::RemoveIf(StreamingData.NonSpatiallyLoadedCells, [this](UWorldPartitionRuntimeCell* Cell) { return !IsCellRelevantFor(Cell->GetClientOnlyVisible()); }))
1435 Вызывает checkf(StreamingData.SpatiallyLoadedCells.Num() == PreviousSpatialCellCount || !StreamingData.HasSpatialIndex(), TEXT("Spatial cells removed after SpatialIndex creation."))
```

<a id="sym-1362709"></a>

## UWorldPartitionRuntimeHashSet::RemoveIrrelevantCells::__anon3e839d221f02

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1431 · function

```
UWorldPartitionRuntimeHashSet::RemoveIrrelevantCells::__anon3e839d221f02(UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 1431–1431

```
1431 Захват лямбды — [this]
1431 Возвращает !IsCellRelevantFor(Cell->GetClientOnlyVisible())
```

<a id="sym-1362710"></a>

## UWorldPartitionRuntimeHashSet::RemoveIrrelevantCells::__anon3e839d222002

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1432 · function

```
UWorldPartitionRuntimeHashSet::RemoveIrrelevantCells::__anon3e839d222002(UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 1432–1432

```
1432 Захват лямбды — [this]
1432 Возвращает !IsCellRelevantFor(Cell->GetClientOnlyVisible())
```

<a id="sym-1362711"></a>

## UWorldPartitionRuntimeHashSet::UpdateRuntimeDataGridMap

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1439 · function

```
void UWorldPartitionRuntimeHashSet::UpdateRuntimeDataGridMap()
```

AST · строки 1439–1467

```
1441 Вызывает RuntimeSpatiallyLoadedDataGridMap.Reset()
1442 Вызывает RuntimeNonSpatiallyLoadedDataGridList.Reset()
1444 Вызывает ForEachStreamingData([this](const FRuntimePartitionStreamingData& StreamingData) { if (StreamingData.SpatiallyLoadedCells.Num()) { TArray<const FRuntimePartitionStreamingData*>& StreamingDataList = RuntimeSpatiallyLoadedDataGridMap.FindOrAdd(StreamingData.Name); StreamingDataList.Add(&StreamingData); } if (StreamingData.NonSpatiallyLoadedCells.Num()) { RuntimeNonSpatiallyLoadedDataGridList.Add(&StreamingData); } return true; })
1459 Если (RuntimeSpatiallyLoadedDataGridMap.IsEmpty())
1461   Вызывает RuntimeSpatiallyLoadedDataGridMap.Empty()
1463 Если (RuntimeNonSpatiallyLoadedDataGridList.IsEmpty())
1465   Вызывает RuntimeNonSpatiallyLoadedDataGridList.Empty()
```

<a id="sym-1362712"></a>

## UWorldPartitionRuntimeHashSet::UpdateRuntimeDataGridMap::__anon3e839d222102

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1445 · function

```
UWorldPartitionRuntimeHashSet::UpdateRuntimeDataGridMap::__anon3e839d222102(const FRuntimePartitionStreamingData& StreamingData)
```

Лямбда AST · строки 1445–1457

```
1444 Захват лямбды — [this]
1446 Если (StreamingData.SpatiallyLoadedCells.Num())
1448   Объявляет — TArray<const FRuntimePartitionStreamingData*>& StreamingDataList = RuntimeSpatiallyLoadedDataGridMap.FindOrAdd(StreamingData.Name);
1449   Вызывает StreamingDataList.Add(&StreamingData)
1452 Если (StreamingData.NonSpatiallyLoadedCells.Num())
1454   Вызывает RuntimeNonSpatiallyLoadedDataGridList.Add(&StreamingData)
1456 Возвращает true
```

<a id="sym-1362713"></a>

## UWorldPartitionRuntimeHashSet::GetStandaloneHLODActorSourceCellOverride

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1469 · function

```
const FGuid * UWorldPartitionRuntimeHashSet::GetStandaloneHLODActorSourceCellOverride(const FGuid & InActorGuid) const
```

Возвращает результат StandaloneHLODActorToSourceCellsMap.Find с аргументами InActorGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1469–1472

```
1471 Возвращает StandaloneHLODActorToSourceCellsMap.Find(InActorGuid)
```

<a id="sym-1362714"></a>

## UWorldPartitionRuntimeHashSet::GetCustomHLODActorSourceCellOverride

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSet.cpp, строка 1474 · function

```
const FGuid * UWorldPartitionRuntimeHashSet::GetCustomHLODActorSourceCellOverride(const FGuid & InActorGuid) const
```

Возвращает результат CustomHLODActorToSourceCellsMap.Find с аргументами InActorGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1474–1477

```
1476 Возвращает CustomHLODActorToSourceCellsMap.Find(InActorGuid)
```

<a id="sym-1362715"></a>

## UWorldPartitionRuntimeHashSet::CreateFrom

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetConversions.cpp, строка 11 · function

```
UWorldPartitionRuntimeHashSet * UWorldPartitionRuntimeHashSet::CreateFrom(const UWorldPartitionRuntimeHash * SrcHash)
```

AST с фрагментами · строки 11–123

```
13 Объявляет — const UWorldPartitionRuntimeSpatialHash* SpatialHash = CastChecked<UWorldPartitionRuntimeSpatialHash>(SrcHash);
14 Объявляет — UWorldPartitionRuntimeHashSet* HashSet = NewObject<UWorldPartitionRuntimeHashSet>(SrcHash->GetOuter(), NAME_None, RF_Transactional);
16 Объявляет — UWorldPartition* WorldPartition = SrcHash->GetTypedOuter<UWorldPartition>();
17 Вызывает check(WorldPartition)
19 Объявляет — FStreamingGenerationNullErrorHandler NullErrorHandler;
20 Объявляет — FActorDescContainerInstanceCollection Collection({ TObjectPtr<UActorDescContainerInstance>(WorldPartition->GetActorDescContainerInstance()) });
21 Объявляет — UWorldPartition::FGenerateStreamingParams Params = UWorldPartition::FGenerateStreamingParams() .SetContainerInstanceCollection(Collection, FStreamingGenerationContainerInstanceCollection::ECollectionType::BaseAndEDLs) .SetErrorHandler(&NullErrorHandler);
25 Объявляет — UWorldPartition::FGenerateStreamingContext Context;
26 Объявляет — TUniquePtr<IStreamingGenerationContext> StreamingGenerationContext = WorldPartition->GenerateStreamingGenerationContext(Params, Context);
27 Если (StreamingGenerationContext.IsValid())
30   Объявляет — TMap<FName, TMap<FName, TSet<const UHLODLayer*>>> GridHLODLayersMap;
31   Объявляет — const UHLODLayer* DefaultHLODLayer = WorldPartition->GetDefaultHLODLayer();
32   Объявляет — const bool bUseAlignedGridLevels = SpatialHash->GetUseAlignedGridLevels();
34   Перебор — for (const FSpatialHashRuntimeGrid& Grid : SpatialHash->Grids)
36     Вызывает GridHLODLayersMap.Add(Grid.GridName)
39   Вызывает StreamingGenerationContext->ForEachActorSetInstance([&GridHLODLayersMap, SpatialHash, DefaultHLODLayer](const IStreamingGenerationContext::FActorSetInstance& ActorSetInstance) { ActorSetInstance.ForEachActor([&GridHLODLayersMap, SpatialHash, DefaultHLODLayer, &ActorSetInstance](const FGuid& ActorGuid) { const IWorldPartitionActorDescInstanceView& ActorDescView = ActorSetInstance.ActorSetContainerInstance->ActorDescViewMap->FindByGuidChecked(ActorGuid); if (const UHLODLayer* HLODLayer = ActorDescView.GetHLODLayer().IsValid() ? Cast<UHLODLayer>(ActorDescView.GetHLODLayer().TryLoad()) : DefaultHLODLayer) { uint32 HLODIndex = 0; while (HLODLayer) { const FName GridName = ActorDescView.GetRuntimeGrid().IsNone() ? SpatialHash->Grids[0].GridName : ActorDescView.GetRuntimeGrid(); PRAGMA_DISABLE_DEPRECATION_WARNINGS const FName HLODGridName = HLODLayer->GetRuntimeGrid(HLODIndex); PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!HLODGridName.IsNone()) { GridHLODLayersMap.FindOrAdd(GridName).FindOrAdd(HLODGridName).Add(HLODLayer); HLODLayer = HLODLayer->GetParentLayer(); HLODIndex++; } else { HLODLayer = nullptr; } } } }); })
71   Перебор — for (const FSpatialHashRuntimeGrid& Grid : SpatialHash->Grids)
73     Если (!Grid.HLODLayer)
75       Объявляет — FRuntimePartitionDesc& RuntimePartitionDesc = HashSet->RuntimePartitions.AddDefaulted_GetRef();
76       Записывает в RuntimePartitionDesc.Name значение Grid.GridName
78       Объявляет — URuntimePartitionLHGrid* LHGrid = NewObject<URuntimePartitionLHGrid>(HashSet, NAME_None);
79       Записывает в LHGrid->Name значение RuntimePartitionDesc.Name
80       Записывает в LHGrid->CellSize значение Grid.CellSize
81       Записывает в LHGrid->Origin значение bUseAlignedGridLevels ? FVector::ZeroVector : FVector(LHGrid->CellSize * -0.5f)
82       Записывает в LHGrid->bIs2D значение true
83       Записывает в LHGrid->bBlockOnSlowStreaming значение Grid.bBlockOnSlowStreaming
84       Записывает в LHGrid->bClientOnlyVisible значение Grid.bClientOnlyVisible
85       Записывает в LHGrid->Priority значение Grid.Priority
86       Записывает в LHGrid->LoadingRange значение Grid.LoadingRange
87       Записывает в LHGrid->HLODIndex значение INDEX_NONE
89       Записывает в RuntimePartitionDesc.MainLayer значение LHGrid
91       Перебор — for (const auto& [HLODGridName, HLODLayers] : GridHLODLayersMap.FindChecked(Grid.GridName))
93         Объявляет — const int32 HLODIndex = RuntimePartitionDesc.HLODSetups.Num();
94         Объявляет — FRuntimePartitionHLODSetup& HLODSetup = RuntimePartitionDesc.HLODSetups.AddDefaulted_GetRef();
96         Записывает в HLODSetup.Name значение HLODGridName
97         Записывает в HLODSetup.HLODLayers значение HLODLayers.Array()
99         Объявляет — URuntimePartitionLHGrid* HLODLHGrid = NewObject<URuntimePartitionLHGrid>(HashSet, NAME_None);
101         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS HLODLHGrid->CellSize = HLODSetup.HLODLayers[0]->GetCellSize();
103         Записывает в HLODLHGrid->LoadingRange значение HLODSetup.HLODLayers[0]->GetLoadingRange()
104         Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS HLODLHGrid->Origin = bUseAlignedGridLevels ? FVector::ZeroVector : FVector(HLODLHGrid->CellSize * -0.5f);
107         Записывает в HLODLHGrid->bIs2D значение true
108         Записывает в HLODSetup.PartitionLayer значение HLODLHGrid
110         Записывает в HLODSetup.PartitionLayer->Name значение HLODSetup.Name
111         Записывает в HLODSetup.PartitionLayer->bBlockOnSlowStreaming значение false
112         Записывает в HLODSetup.PartitionLayer->bClientOnlyVisible значение true
113         Записывает в HLODSetup.PartitionLayer->Priority значение 0
114         Записывает в HLODSetup.PartitionLayer->HLODIndex значение HLODIndex
119   Вызывает WorldPartition->FlushStreaming()
122 Возвращает HashSet
```

<a id="sym-1362716"></a>

## UWorldPartitionRuntimeHashSet::CreateFrom::__anonc891a8db0102

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetConversions.cpp, строка 40 · function

```
UWorldPartitionRuntimeHashSet::CreateFrom::__anonc891a8db0102(const IStreamingGenerationContext::FActorSetInstance& ActorSetInstance)
```

Лямбда AST с фрагментами · строки 40–69

```
39 Захват лямбды — [&GridHLODLayersMap, SpatialHash, DefaultHLODLayer]
41 Вызывает ActorSetInstance.ForEachActor([&GridHLODLayersMap, SpatialHash, DefaultHLODLayer, &ActorSetInstance](const FGuid& ActorGuid) { const IWorldPartitionActorDescInstanceView& ActorDescView = ActorSetInstance.ActorSetContainerInstance->ActorDescViewMap->FindByGuidChecked(ActorGuid); if (const UHLODLayer* HLODLayer = ActorDescView.GetHLODLayer().IsValid() ? Cast<UHLODLayer>(ActorDescView.GetHLODLayer().TryLoad()) : DefaultHLODLayer) { uint32 HLODIndex = 0; while (HLODLayer) { const FName GridName = ActorDescView.GetRuntimeGrid().IsNone() ? SpatialHash->Grids[0].GridName : ActorDescView.GetRuntimeGrid(); PRAGMA_DISABLE_DEPRECATION_WARNINGS const FName HLODGridName = HLODLayer->GetRuntimeGrid(HLODIndex); PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!HLODGridName.IsNone()) { GridHLODLayersMap.FindOrAdd(GridName).FindOrAdd(HLODGridName).Add(HLODLayer); HLODLayer = HLODLayer->GetParentLayer(); HLODIndex++; } else { HLODLayer = nullptr; } } } })
```

<a id="sym-1362717"></a>

## UWorldPartitionRuntimeHashSet::CreateFrom::__anonc891a8db0102::__anonc891a8db0202

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetConversions.cpp, строка 42 · function

```
UWorldPartitionRuntimeHashSet::CreateFrom::__anonc891a8db0102::__anonc891a8db0202(const FGuid& ActorGuid)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1362717)

<a id="sym-1362718"></a>

## GetStreamingCellVisualizeMode

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetDebugDraw.cpp, строка 34 · function

```
EWorldPartitionRuntimeCellVisualizeMode GetStreamingCellVisualizeMode()
```

AST · строки 34–38

```
36 Объявляет — const EWorldPartitionRuntimeCellVisualizeMode VisualizeMode = FWorldPartitionDebugHelper::IsRuntimeSpatialHashCellStreamingPriorityShown() ? EWorldPartitionRuntimeCellVisualizeMode::StreamingPriority : EWorldPartitionRuntimeCellVisualizeMode::StreamingStatus;
37 Возвращает VisualizeMode
```

<a id="sym-1362719"></a>

## GetDataLayerDebugColors

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetDebugDraw.cpp, строка 40 · function

```
TMap<FName,FColor> GetDataLayerDebugColors(const UWorldPartition * InWorldPartition)
```

AST · строки 40–52

```
42 Объявляет — TMap<FName, FColor> DebugColors;
43 Если (const UDataLayerManager* DataLayerManager = InWorldPartition->GetDataLayerManager())
45   Вызывает DataLayerManager->ForEachDataLayerInstance([&DebugColors](UDataLayerInstance* DataLayerInstance) { DebugColors.Add(DataLayerInstance->GetFName(), DataLayerInstance->GetDebugColor()); return true; })
51 Возвращает DebugColors
```

<a id="sym-1362720"></a>

## GetDataLayerDebugColors::__anon1545c2d70102

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetDebugDraw.cpp, строка 46 · function

```
GetDataLayerDebugColors::__anon1545c2d70102(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 46–49

```
45 Захват лямбды — [&DebugColors]
47 Вызывает DebugColors.Add(DataLayerInstance->GetFName(), DataLayerInstance->GetDebugColor())
48 Возвращает true
```

<a id="sym-1362721"></a>

## IsDebugCellShown

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetDebugDraw.cpp, строка 54 · function

```
bool IsDebugCellShown(UWorldPartitionRuntimeCell * Cell)
```

AST · строки 54–61

```
56 Объявляет — UWorldPartitionRuntimeCellData* RuntimeCellData = Cell->RuntimeCellData;
57 Возвращает ((RuntimeCellData->HierarchicalLevel >= GShowRuntimeHashSetDebugDisplayLevel) && (RuntimeCellData->HierarchicalLevel < (GShowRuntimeHashSetDebugDisplayLevel + GShowRuntimeHashSetDebugDisplayLevelCount)) && (GShowRuntimeHashSetDebugDisplayMode != 3 || (!Cell->GetDataLayers().Num() && !Cell->GetContentBundleID().IsValid())) && Cell->IsDebugShown())
```

<a id="sym-1362722"></a>

## UWorldPartitionRuntimeHashSet::Draw2D

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetDebugDraw.cpp, строка 63 · function

```
bool UWorldPartitionRuntimeHashSet::Draw2D(FWorldPartitionDraw2DContext & DrawContext) const
```

AST с фрагментами · строки 63–369

```
65 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionRuntimeHashSet::Draw2D)
67 Объявляет — const UWorldPartition* WorldPartition = GetOuterUWorldPartition();
68 Объявляет — const TArray<FWorldPartitionStreamingSource>& Sources = WorldPartition->GetStreamingSources();
70 Если (!Sources.Num())
72   Возвращает false
75 Объявляет — TMap<FName, TArray<const FRuntimePartitionStreamingData*>> FilteredStreamingObjects;
76 Вызывает ForEachStreamingData([&FilteredStreamingObjects](const FRuntimePartitionStreamingData& StreamingData) { if (StreamingData.SpatiallyLoadedCells.Num()) { if (FWorldPartitionDebugHelper::IsDebugRuntimeHashGridShown(StreamingData.Name)) { FilteredStreamingObjects.FindOrAdd(StreamingData.Name).Add(&StreamingData); } } return true; })
88 Если (!FilteredStreamingObjects.Num())
90   Возвращает false
93 Объявляет — const FTransform WorldPartitionTransform = WorldPartition->GetInstanceTransform();
94 Объявляет — const FTransform2D LocalWPToGlobal(FQuat2D(FMath::DegreesToRadians(WorldPartitionTransform.Rotator().Yaw)), FVector2D(WorldPartitionTransform.GetLocation()));
95 Объявляет — const FTransform2D GlobalToLocalWP = LocalWPToGlobal.Inverse();
96 Объявляет — const FBox2D& WorldRegion = DrawContext.GetWorldRegion();
97 Объявляет — const FVector2D WorldRegionSize = WorldRegion.GetSize();
98 Объявляет — TArray<FVector2D> Points;
99 Вызывает Points.Add(GlobalToLocalWP.TransformPoint(WorldRegion.Min))
100 Вызывает Points.Add(GlobalToLocalWP.TransformPoint(WorldRegion.Min + FVector2D(WorldRegionSize.X, 0)))
101 Вызывает Points.Add(GlobalToLocalWP.TransformPoint(WorldRegion.Min + WorldRegionSize))
102 Вызывает Points.Add(GlobalToLocalWP.TransformPoint(WorldRegion.Min + FVector2D(0, WorldRegionSize.Y)))
103 Объявляет — const FBox2D LocalRegion(Points);
105 Объявляет — const FBox2D& CanvasRegion = DrawContext.GetCanvasRegion();
106 Объявляет — const int32 GridScreenWidthDivider = DrawContext.IsDetailedMode() ? FilteredStreamingObjects.Num() : 1;
107 Объявляет — const float GridScreenWidthShrinkSize = GridScreenWidthDivider > 1 ? 20.f : 0.f;
108 Объявляет — const float CanvasMaxScreenWidth = CanvasRegion.GetSize().X;
109 Объявляет — const float GridMaxScreenWidth = CanvasMaxScreenWidth / GridScreenWidthDivider;
110 Объявляет — const float GridEffectiveScreenWidth = FMath::Min(GridMaxScreenWidth, CanvasRegion.GetSize().Y) - GridScreenWidthShrinkSize;
111 Объявляет — const FVector2D PartitionCanvasSize = FVector2D(CanvasRegion.GetSize().GetMin());
112 Объявляет — const FVector2D GridScreenExtent = FVector2D(GridEffectiveScreenWidth, GridEffectiveScreenWidth);
113 Объявляет — const FVector2D GridScreenHalfExtent = 0.5f * GridScreenExtent;
114 Объявляет — const FVector2D GridScreenInitialOffset = CanvasRegion.Min;
116 Объявляет — float DynamicLoadingRangeScale2D = 1.f;
117 Объявляет — float DynamicLoadingRangeScale3D = 1.f;
118 Ветка препроцессора — #if WITH_EDITOR
119   Если (UWorldPartitionSubsystem* WorldPartitionSubsystem = UWorld::GetSubsystem<UWorldPartitionSubsystem>(GetWorld()))
121     Объявляет — const FDynamicLoadingRangeScales& Scales = WorldPartitionSubsystem->GetDynamicLoadingRangeScales();
122     Записывает в DynamicLoadingRangeScale2D значение Scales.Scale2D
123     Записывает в DynamicLoadingRangeScale3D значение Scales.Scale3D
127 Объявляет — auto DrawStreamingData = [this, &WorldPartitionTransform, DynamicLoadingRangeScale2D, DynamicLoadingRangeScale3D](const FRuntimePartitionStreamingData* StreamingData, const FBox2D& Region2D, const FBox2D& GridScreenBounds, TFunctionRef<FVector2D(const FVector2D&, bool)> InWorldToScreen, FWorldPartitionDraw2DContext& DrawContext) { const UWorldPartition* WorldPartition = GetOuterUWorldPartition(); const TArray<FWorldPartitionStreamingSource>& Sources = WorldPartition->GetStreamingSources(); const FBox Region(FVector(Region2D.Min.X, Region2D.Min.Y, 0), FVector(Region2D.Max.X, Region2D.Max.Y, 0)); const UWorld* OwningWorld = WorldPartition->GetWorld(); const EWorldPartitionRuntimeCellVisualizeMode VisualizeMode = GetStreamingCellVisualizeMode(); const UContentBundleManager* ContentBundleManager = OwningWorld->ContentBundleManager; TMap<FName, FColor> DataLayerDebugColors = GetDataLayerDebugColors(WorldPartition); auto WorldToScreen = [&](const FVector2D& Pos, bool bIsLocal = true) { return InWorldToScreen(Pos, bIsLocal); }; TArray<const UWorldPartitionRuntimeCell*> FilteredCells; const FBox Region3D(FVector(Region.Min.X, Region.Min.Y, -HALF_WORLD_MAX), FVector(Region.Max.X, Region.Max.Y, HALF_WORLD_MAX)); auto FilterCell = [&FilteredCells](UWorldPartitionRuntimeCell* Cell) { if (IsDebugCellShown(Cell)) { FilteredCells.Add(Cell); } }; if (StreamingData->SpatialIndex.IsValid()) { StreamingData->SpatialIndex->ForEachIntersectingElement(Region3D, FilterCell); } if (StreamingData->SpatialIndex2D.IsValid()) { StreamingData->SpatialIndex2D->ForEachIntersectingElement(Region2D, FilterCell); } if (FilteredCells.Num()) { for (const UWorldPartitionRuntimeCell* Cell : FilteredCells) { // Draw fixed cell bounds const FVector2D CellBoundsSize = FVector2D(Cell->GetCellBounds().GetSize()); const FVector2D CellBoundsMin = FVector2D(Cell->GetCellBounds().Min); DrawContext.LocalDrawTile(GridScreenBounds, CellBoundsMin, CellBoundsSize, FLinearColor::Gray.CopyWithNewOpacity(0.05f), WorldToScreen); DrawContext.LocalDrawBox(GridScreenBounds, CellBoundsMin, CellBoundsSize, FLinearColor::Black.CopyWithNewOpacity(0.05f), 1, WorldToScreen); // Draw streaming cell bounds const FVector2D CellStreamingBoundsSize = FVector2D(Cell->GetStreamingBounds().GetSize()); const FVector2D CellStreamingBoundsMin = FVector2D(Cell->GetStreamingBounds().Min); float CellOpacity = 0.0f; TArray<FLinearColor> CellColors; switch (GShowRuntimeHashSetDebugDisplayMode) { case 0: case 3: CellColors.Add(Cell->GetDebugColor(VisualizeMode)); CellOpacity = (VisualizeMode == EWorldPartitionRuntimeCellVisualizeMode::StreamingPriority) ? 0.75f : 0.25f / FMath::Max<float>(GShowRuntimeHashSetDebugDisplayLevelCount, 1); break; case 1: if (DataLayerDebugColors.Num() && Cell->GetDataLayers().Num()) { for (const FName& DataLayer : Cell->GetDataLayers()) { CellColors.Add(DataLayerDebugColors[DataLayer]); } CellOpacity = 0.67f; } break; case 2: if (ContentBundleManager && Cell->GetContentBundleID().IsValid()) { if (const FContentBundleBase* ContentBundle = ContentBundleManager->GetContentBundle(OwningWorld, Cell->GetContentBundleID())) { check(ContentBundle->GetDescriptor()); CellColors.Add(ContentBundle->GetDescriptor()->GetDebugColor()); CellOpacity = 0.67f; } } break; } if (CellColors.IsEmpty()) { CellColors.Add(FLinearColor::White); CellOpacity = 0.1f; } FVector2D::FReal BoundsOffsetX = 0; const FVector2D::FReal BoundsOffsetStepX = CellStreamingBoundsSize.X / CellColors.Num(); for (const FLinearColor& CellColor : CellColors) { const FVector2D EffectiveCellStreamingBoundsMin(CellStreamingBoundsMin.X + BoundsOffsetX, CellStreamingBoundsMin.Y); const FVector2D EffectiveCellStreamingBoundsSize(BoundsOffsetStepX, CellStreamingBoundsSize.Y); DrawContext.LocalDrawTile(GridScreenBounds, EffectiveCellStreamingBoundsMin, EffectiveCellStreamingBoundsSize, CellColor.CopyWithNewOpacity(CellOpacity), WorldToScreen); BoundsOffsetX += BoundsOffsetStepX; } DrawContext.LocalDrawBox(GridScreenBounds, CellStreamingBoundsMin, CellStreamingBoundsSize, FLinearColor::Black, 1, WorldToScreen); } } // Draw X/Y Axis if (DrawContext.GetDrawGridAxis()) { DrawContext.PushDrawSegment(GridScreenBounds, WorldToScreen(FVector2D(-1638400.f, 0.f), false), WorldToScreen(FVector2D(1638400.f, 0.f), false), FLinearColor::Red, 3); DrawContext.PushDrawSegment(GridScreenBounds, WorldToScreen(FVector2D(0.f, -1638400.f), false), WorldToScreen(FVector2D(0.f, 1638400.f), false), FLinearColor::Green, 3); } // Draw Grid Bounds if (DrawContext.GetDrawGridBounds()) { const FBox2D Bounds = GridScreenBounds.ExpandBy(FVector2D(10)); const FVector2D Size = GridScreenBounds.GetSize(); DrawContext.PushDrawBox(Bounds, GridScreenBounds.Min, GridScreenBounds.Min + FVector2D(Size.X, 0), GridScreenBounds.Max, GridScreenBounds.Min + FVector2D(0, Size.Y), FLinearColor::White, 1); } // Draw Streaming Sources for (const FWorldPartitionStreamingSource& Source : Sources) { const FColor Color = Source.GetDebugColor(); Source.ForEachShape(StreamingData->GetLoadingRange(), StreamingData->Name, true, [&Color, &WorldToScreen, &GridScreenBounds, &DrawContext, &Source, DynamicLoadingRangeScale2D, DynamicLoadingRangeScale3D, this](const FSphericalSector& Shape) { check(!Shape.IsNearlyZero()) float DynamicLoadingRangeScale = (Source.bForce2D) ? DynamicLoadingRangeScale2D : DynamicLoadingRangeScale3D; // Spherical Sector const FVector2D Center2D(FVector2D(Shape.GetCenter())); const FSphericalSector::FReal Angle = Shape.GetAngle(); const int32 MaxSegments = FMath::Max(4, FMath::CeilToInt(64 * Angle / 360.f)); const float AngleIncrement = Angle / MaxSegments; const FVector2D Axis = FVector2D(Shape.GetAxis()); const FVector Startup = FRotator(0, -0.5f * Angle, 0).RotateVector(Shape.GetScaledAxis() * DynamicLoadingRangeScale); FVector2D LineStart = FVector2D(Startup); if (!Shape.IsSphere()) { // Draw sector start axis DrawContext.PushDrawSegment(GridScreenBounds, WorldToScreen(Center2D), WorldToScreen(Center2D + LineStart), Color, 2); } // Draw sector Arc for (int32 i = 1; i <= MaxSegments; i++) { FVector2D LineEnd = FVector2D(FRotator(0, AngleIncrement * i, 0).RotateVector(Startup)); DrawContext.PushDrawSegment(GridScreenBounds, WorldToScreen(Center2D + LineStart), WorldToScreen(Center2D + LineEnd), Color, 2); LineStart = LineEnd; } // If sphere, close circle, else draw sector end axis DrawContext.PushDrawSegment(GridScreenBounds, WorldToScreen(Center2D + LineStart), WorldToScreen(Center2D + (Shape.IsSphere() ? FVector2D(Startup) : FVector2D::ZeroVector)), Color, 2); // Draw direction vector DrawContext.PushDrawSegment(GridScreenBounds, WorldToScreen(Center2D), WorldToScreen(Center2D + Axis * Shape.GetRadius() * DynamicLoadingRangeScale), Color, 4); }); // Draw velocity vector const FVector2D Velocity2D = FVector2D(Source.Velocity); if (!Velocity2D.IsNearlyZero()) { const FVector2D Center2D = FVector2D(Source.Location); DrawContext.PushDrawSegment(GridScreenBounds, WorldToScreen(Center2D), WorldToScreen(Center2D + Velocity2D.GetSafeNormal() * StreamingData->GetLoadingRange() * 0.5f), Color, 1); } } };
297 Объявляет — FBox GridsShapeBounds(ForceInit);
298 Объявляет — FBox2D GridsBounds(ForceInit);
299 Объявляет — int32 GridIndex = 0;
300 Перебор — for (auto& [Name, StreamingDataList] : FilteredStreamingObjects)
302   Перебор — for (const FWorldPartitionStreamingSource& Source : Sources)
304     Вызывает Source.ForEachShape(StreamingDataList[0]->GetLoadingRange(), Name, true, [&GridsShapeBounds](const FSphericalSector& Shape) { GridsShapeBounds += Shape.CalcBounds(); })
307   Объявляет — FVector2D GridReferenceWorldPos;
308   Объявляет — FVector2D WorldRegionExtent;
310   Если (DrawContext.IsDetailedMode())
312     Записывает в GridReferenceWorldPos значение FVector2D(GridsShapeBounds.GetCenter())
313     Записывает в WorldRegionExtent значение FVector2D(GridsShapeBounds.ExpandBy(GridsShapeBounds.GetExtent() * 0.1f).GetExtent().GetMax())
315   Иначе
317     Записывает в GridReferenceWorldPos значение FVector2D(WorldRegion.GetCenter())
318     Записывает в WorldRegionExtent значение FVector2D(WorldRegion.GetExtent().GetMax())
321   Объявляет — const FVector2D GridScreenOffset = GridScreenInitialOffset + ((float)GridIndex * FVector2D(GridMaxScreenWidth, 0.f)) + GridScreenHalfExtent + FVector2D(GridScreenWidthShrinkSize * 0.5f);
322   Объявляет — const FVector2D WorldToScreenScale = GridScreenHalfExtent / WorldRegionExtent;
323   Объявляет — const FBox2D GridScreenBounds(GridScreenOffset - GridScreenHalfExtent, GridScreenOffset + GridScreenHalfExtent);
325   Объявляет — auto WorldToScreen = [&](const FVector2D& LocalWorldPos, bool bIsLocalWorldPos = true) { FVector2D GlocalPos = bIsLocalWorldPos ? LocalWPToGlobal.TransformPoint(LocalWorldPos) : LocalWorldPos; return (WorldToScreenScale * (GlocalPos - GridReferenceWorldPos)) + GridScreenOffset; };
331   Перебор — for (const FRuntimePartitionStreamingData* StreamingData : StreamingDataList)
333     Вызывает DrawStreamingData(StreamingData, LocalRegion, GridScreenBounds, WorldToScreen, DrawContext)
336   Обновляет GridsBounds операцией += с GridScreenBounds
338   Если (DrawContext.IsDetailedMode())
340     Объявляет — FVector2D GridInfoPos = GridScreenOffset - GridScreenHalfExtent;
341     Объявляет — FWorldPartitionCanvasMultiLineText MultiLineText;
342     Вызывает MultiLineText.Emplace(UWorld::RemovePIEPrefix(FPaths::GetBaseFilename(WorldPartition->GetPackage()->GetName())), FLinearColor::White)
343     Объявляет — FString GridInfoText = FString::Printf(TEXT("%s | %d m"), *Name.ToString(), int32(StreamingDataList[0]->GetLoadingRange() * 0.01f));
344     Вызывает MultiLineText.Emplace(GridInfoText, FLinearColor::Yellow)
345     Объявляет — FWorldPartitionCanvasMultiLineTextItem Item(GridInfoPos, MultiLineText);
346     Вызывает DrawContext.PushDrawText(Item)
349   Операция — ++GridIndex
352 Объявляет — FBox2D DesiredWorldBounds(ForceInit);
353 Если (GridsShapeBounds.IsValid)
356   Объявляет — FBox2D GridsShapeBounds2D = FBox2D(FVector2D(GridsShapeBounds.Min.X, GridsShapeBounds.Min.Y), FVector2D(GridsShapeBounds.Max.X, GridsShapeBounds.Max.Y));
357   Объявляет — FVector2D CenterGlobalPos = LocalWPToGlobal.TransformPoint(GridsShapeBounds2D.GetCenter());
359   Объявляет — FVector2D Extent = FVector2D(GridsShapeBounds2D.GetExtent().GetMax());
361   Записывает в GridsShapeBounds2D значение FBox2D(CenterGlobalPos - Extent, CenterGlobalPos + Extent)
363   Записывает в DesiredWorldBounds значение GridsShapeBounds2D.ExpandBy(GridsShapeBounds2D.GetExtent() * 0.1f)
365 Вызывает DrawContext.SetDesiredWorldBounds(DesiredWorldBounds)
366 Вызывает DrawContext.SetUsedCanvasBounds(GridsBounds)
368 Возвращает true
```

<a id="sym-1362723"></a>

## UWorldPartitionRuntimeHashSet::Draw2D::__anon1545c2d70202

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetDebugDraw.cpp, строка 77 · function

```
UWorldPartitionRuntimeHashSet::Draw2D::__anon1545c2d70202(const FRuntimePartitionStreamingData& StreamingData)
```

Лямбда AST · строки 77–86

```
76 Захват лямбды — [&FilteredStreamingObjects]
78 Если (StreamingData.SpatiallyLoadedCells.Num())
80   Если (FWorldPartitionDebugHelper::IsDebugRuntimeHashGridShown(StreamingData.Name))
82     Вызывает FilteredStreamingObjects.FindOrAdd(StreamingData.Name).Add(&StreamingData)
85 Возвращает true
```

<a id="sym-1362724"></a>

## UWorldPartitionRuntimeHashSet::Draw2D::__anon1545c2d70302

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetDebugDraw.cpp, строка 128 · function

```
UWorldPartitionRuntimeHashSet::Draw2D::__anon1545c2d70302(const FRuntimePartitionStreamingData* StreamingData, const FBox2D& Region2D, const FBox2D& GridScreenBounds, TFunctionRef<FVector2D(const FVector2D&, bool)> InWorldToScreen, FWorldPartitionDraw2DContext& DrawContext)
```

Лямбда AST с фрагментами · строки 128–295

```
127 Захват лямбды — [this, &WorldPartitionTransform, DynamicLoadingRangeScale2D, DynamicLoadingRangeScale3D]
129 Объявляет — const UWorldPartition* WorldPartition = GetOuterUWorldPartition();
130 Объявляет — const TArray<FWorldPartitionStreamingSource>& Sources = WorldPartition->GetStreamingSources();
132 Объявляет — const FBox Region(FVector(Region2D.Min.X, Region2D.Min.Y, 0), FVector(Region2D.Max.X, Region2D.Max.Y, 0));
133 Объявляет — const UWorld* OwningWorld = WorldPartition->GetWorld();
134 Объявляет — const EWorldPartitionRuntimeCellVisualizeMode VisualizeMode = GetStreamingCellVisualizeMode();
135 Объявляет — const UContentBundleManager* ContentBundleManager = OwningWorld->ContentBundleManager;
136 Объявляет — TMap<FName, FColor> DataLayerDebugColors = GetDataLayerDebugColors(WorldPartition);
138 Объявляет — auto WorldToScreen = [&](const FVector2D& Pos, bool bIsLocal = true) { return InWorldToScreen(Pos, bIsLocal); };
143 Объявляет — TArray<const UWorldPartitionRuntimeCell*> FilteredCells;
144 Объявляет — const FBox Region3D(FVector(Region.Min.X, Region.Min.Y, -HALF_WORLD_MAX), FVector(Region.Max.X, Region.Max.Y, HALF_WORLD_MAX));
146 Объявляет — auto FilterCell = [&FilteredCells](UWorldPartitionRuntimeCell* Cell) { if (IsDebugCellShown(Cell)) { FilteredCells.Add(Cell); } };
154 Если (StreamingData->SpatialIndex.IsValid())
156   Вызывает StreamingData->SpatialIndex->ForEachIntersectingElement(Region3D, FilterCell)
159 Если (StreamingData->SpatialIndex2D.IsValid())
161   Вызывает StreamingData->SpatialIndex2D->ForEachIntersectingElement(Region2D, FilterCell)
164 Если (FilteredCells.Num())
166   Перебор — for (const UWorldPartitionRuntimeCell* Cell : FilteredCells)
169     Объявляет — const FVector2D CellBoundsSize = FVector2D(Cell->GetCellBounds().GetSize());
170     Объявляет — const FVector2D CellBoundsMin = FVector2D(Cell->GetCellBounds().Min);
171     Вызывает DrawContext.LocalDrawTile(GridScreenBounds, CellBoundsMin, CellBoundsSize, FLinearColor::Gray.CopyWithNewOpacity(0.05f), WorldToScreen)
172     Вызывает DrawContext.LocalDrawBox(GridScreenBounds, CellBoundsMin, CellBoundsSize, FLinearColor::Black.CopyWithNewOpacity(0.05f), 1, WorldToScreen)
175     Объявляет — const FVector2D CellStreamingBoundsSize = FVector2D(Cell->GetStreamingBounds().GetSize());
176     Объявляет — const FVector2D CellStreamingBoundsMin = FVector2D(Cell->GetStreamingBounds().Min);
178     Объявляет — float CellOpacity = 0.0f;
179     Объявляет — TArray<FLinearColor> CellColors;
181     Выбор ветви — switch (GShowRuntimeHashSetDebugDisplayMode)
183       Ветка 0
184       Ветка 3
185         Вызывает CellColors.Add(Cell->GetDebugColor(VisualizeMode))
186         Записывает в CellOpacity значение (VisualizeMode == EWorldPartitionRuntimeCellVisualizeMode::StreamingPriority) ? 0.75f : 0.25f / FMath::Max<float>(GShowRuntimeHashSetDebugDisplayLevelCount, 1)
187         Выходит из ближайшего цикла или switch — break;
188       Ветка 1
189         Если (DataLayerDebugColors.Num() && Cell->GetDataLayers().Num())
191           Перебор — for (const FName& DataLayer : Cell->GetDataLayers())
193             Вызывает CellColors.Add(DataLayerDebugColors[DataLayer])
195           Записывает в CellOpacity значение 0.67f
197         Выходит из ближайшего цикла или switch — break;
198       Ветка 2
199         Если (ContentBundleManager && Cell->GetContentBundleID().IsValid())
201           Если (const FContentBundleBase* ContentBundle = ContentBundleManager->GetContentBundle(OwningWorld, Cell->GetContentBundleID()))
203             Вызывает check(ContentBundle->GetDescriptor())
204             Вызывает CellColors.Add(ContentBundle->GetDescriptor()->GetDebugColor())
205             Записывает в CellOpacity значение 0.67f
208         Выходит из ближайшего цикла или switch — break;
211     Если (CellColors.IsEmpty())
213       Вызывает CellColors.Add(FLinearColor::White)
214       Записывает в CellOpacity значение 0.1f
217     Объявляет — FVector2D::FReal BoundsOffsetX = 0;
218     Объявляет — const FVector2D::FReal BoundsOffsetStepX = CellStreamingBoundsSize.X / CellColors.Num();
219     Перебор — for (const FLinearColor& CellColor : CellColors)
221       Объявляет — const FVector2D EffectiveCellStreamingBoundsMin(CellStreamingBoundsMin.X + BoundsOffsetX, CellStreamingBoundsMin.Y);
222       Объявляет — const FVector2D EffectiveCellStreamingBoundsSize(BoundsOffsetStepX, CellStreamingBoundsSize.Y);
223       Вызывает DrawContext.LocalDrawTile(GridScreenBounds, EffectiveCellStreamingBoundsMin, EffectiveCellStreamingBoundsSize, CellColor.CopyWithNewOpacity(CellOpacity), WorldToScreen)
224       Обновляет BoundsOffsetX операцией += с BoundsOffsetStepX
227     Вызывает DrawContext.LocalDrawBox(GridScreenBounds, CellStreamingBoundsMin, CellStreamingBoundsSize, FLinearColor::Black, 1, WorldToScreen)
232 Если (DrawContext.GetDrawGridAxis())
234   Вызывает DrawContext.PushDrawSegment(GridScreenBounds, WorldToScreen(FVector2D(-1638400.f, 0.f), false), WorldToScreen(FVector2D(1638400.f, 0.f), false), FLinearColor::Red, 3)
235   Вызывает DrawContext.PushDrawSegment(GridScreenBounds, WorldToScreen(FVector2D(0.f, -1638400.f), false), WorldToScreen(FVector2D(0.f, 1638400.f), false), FLinearColor::Green, 3)
239 Если (DrawContext.GetDrawGridBounds())
241   Объявляет — const FBox2D Bounds = GridScreenBounds.ExpandBy(FVector2D(10));
242   Объявляет — const FVector2D Size = GridScreenBounds.GetSize();
243   Вызывает DrawContext.PushDrawBox(Bounds, GridScreenBounds.Min, GridScreenBounds.Min + FVector2D(Size.X, 0), GridScreenBounds.Max, GridScreenBounds.Min + FVector2D(0, Size.Y), FLinearColor::White, 1)
247 Перебор — for (const FWorldPartitionStreamingSource& Source : Sources)
249   Объявляет — const FColor Color = Source.GetDebugColor();
250   Вызывает Source.ForEachShape(StreamingData->GetLoadingRange(), StreamingData->Name, true, [&Color, &WorldToScreen, &GridScreenBounds, &DrawContext, &Source, DynamicLoadingRangeScale2D, DynamicLoadingRangeScale3D, this](const FSphericalSector& Shape) { check(!Shape.IsNearlyZero()) float DynamicLoadingRangeScale = (Source.bForce2D) ? DynamicLoadingRangeScale2D : DynamicLoadingRangeScale3D; // Spherical Sector const FVector2D Center2D(FVector2D(Shape.GetCenter())); const FSphericalSector::FReal Angle = Shape.GetAngle(); const int32 MaxSegments = FMath::Max(4, FMath::CeilToInt(64 * Angle / 360.f)); const float AngleIncrement = Angle / MaxSegments; const FVector2D Axis = FVector2D(Shape.GetAxis()); const FVector Startup = FRotator(0, -0.5f * Angle, 0).RotateVector(Shape.GetScaledAxis() * DynamicLoadingRangeScale); FVector2D LineStart = FVector2D(Startup); if (!Shape.IsSphere()) { // Draw sector start axis DrawContext.PushDrawSegment(GridScreenBounds, WorldToScreen(Center2D), WorldToScreen(Center2D + LineStart), Color, 2); } // Draw sector Arc for (int32 i = 1; i <= MaxSegments; i++) { FVector2D LineEnd = FVector2D(FRotator(0, AngleIncrement * i, 0).RotateVector(Startup)); DrawContext.PushDrawSegment(GridScreenBounds, WorldToScreen(Center2D + LineStart), WorldToScreen(Center2D + LineEnd), Color, 2); LineStart = LineEnd; } // If sphere, close circle, else draw sector end axis DrawContext.PushDrawSegment(GridScreenBounds, WorldToScreen(Center2D + LineStart), WorldToScreen(Center2D + (Shape.IsSphere() ? FVector2D(Startup) : FVector2D::ZeroVector)), Color, 2); // Draw direction vector DrawContext.PushDrawSegment(GridScreenBounds, WorldToScreen(Center2D), WorldToScreen(Center2D + Axis * Shape.GetRadius() * DynamicLoadingRangeScale), Color, 4); })
287   Объявляет — const FVector2D Velocity2D = FVector2D(Source.Velocity);
289   Если (!Velocity2D.IsNearlyZero())
291     Объявляет — const FVector2D Center2D = FVector2D(Source.Location);
292     Вызывает DrawContext.PushDrawSegment(GridScreenBounds, WorldToScreen(Center2D), WorldToScreen(Center2D + Velocity2D.GetSafeNormal() * StreamingData->GetLoadingRange() * 0.5f), Color, 1)
```

<a id="sym-1362725"></a>

## UWorldPartitionRuntimeHashSet::Draw2D::__anon1545c2d70302::__anon1545c2d70402

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetDebugDraw.cpp, строка 139 · function

```
UWorldPartitionRuntimeHashSet::Draw2D::__anon1545c2d70302::__anon1545c2d70402(const FVector2D& Pos, bool bIsLocal = true)
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — [&]
140 Возвращает InWorldToScreen(Pos, bIsLocal)
```

<a id="sym-1362726"></a>

## UWorldPartitionRuntimeHashSet::Draw2D::__anon1545c2d70302::__anon1545c2d70502

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetDebugDraw.cpp, строка 147 · function

```
UWorldPartitionRuntimeHashSet::Draw2D::__anon1545c2d70302::__anon1545c2d70502(UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 147–152

```
146 Захват лямбды — [&FilteredCells]
148 Если (IsDebugCellShown(Cell))
150   Вызывает FilteredCells.Add(Cell)
```

<a id="sym-1362727"></a>

## UWorldPartitionRuntimeHashSet::Draw2D::__anon1545c2d70302::__anon1545c2d70602

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetDebugDraw.cpp, строка 251 · function

```
UWorldPartitionRuntimeHashSet::Draw2D::__anon1545c2d70302::__anon1545c2d70602(const FSphericalSector& Shape)
```

Лямбда AST с фрагментами · строки 251–284

```
250 Захват лямбды — [&Color, &WorldToScreen, &GridScreenBounds, &DrawContext, &Source, DynamicLoadingRangeScale2D, DynamicLoadingRangeScale3D, this]
252 Вызывает check(!Shape.IsNearlyZero())
254 Объявляет — float DynamicLoadingRangeScale = (Source.bForce2D) ? DynamicLoadingRangeScale2D : DynamicLoadingRangeScale3D;
257 Объявляет — const FVector2D Center2D(FVector2D(Shape.GetCenter()));
258 Объявляет — const FSphericalSector::FReal Angle = Shape.GetAngle();
259 Объявляет — const int32 MaxSegments = FMath::Max(4, FMath::CeilToInt(64 * Angle / 360.f));
260 Объявляет — const float AngleIncrement = Angle / MaxSegments;
261 Объявляет — const FVector2D Axis = FVector2D(Shape.GetAxis());
262 Объявляет — const FVector Startup = FRotator(0, -0.5f * Angle, 0).RotateVector(Shape.GetScaledAxis() * DynamicLoadingRangeScale);
263 Объявляет — FVector2D LineStart = FVector2D(Startup);
265 Если (!Shape.IsSphere())
268   Вызывает DrawContext.PushDrawSegment(GridScreenBounds, WorldToScreen(Center2D), WorldToScreen(Center2D + LineStart), Color, 2)
272 Цикл — for (int32 i = 1; i <= MaxSegments; i++)
274   Объявляет — FVector2D LineEnd = FVector2D(FRotator(0, AngleIncrement * i, 0).RotateVector(Startup));
275   Вызывает DrawContext.PushDrawSegment(GridScreenBounds, WorldToScreen(Center2D + LineStart), WorldToScreen(Center2D + LineEnd), Color, 2)
276   Записывает в LineStart значение LineEnd
280 Вызывает DrawContext.PushDrawSegment(GridScreenBounds, WorldToScreen(Center2D + LineStart), WorldToScreen(Center2D + (Shape.IsSphere() ? FVector2D(Startup) : FVector2D::ZeroVector)), Color, 2)
283 Вызывает DrawContext.PushDrawSegment(GridScreenBounds, WorldToScreen(Center2D), WorldToScreen(Center2D + Axis * Shape.GetRadius() * DynamicLoadingRangeScale), Color, 4)
```

<a id="sym-1362728"></a>

## UWorldPartitionRuntimeHashSet::Draw2D::__anon1545c2d70702

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetDebugDraw.cpp, строка 304 · function

```
UWorldPartitionRuntimeHashSet::Draw2D::__anon1545c2d70702(const FSphericalSector& Shape)
```

Лямбда AST · строки 304–304

```
304 Захват лямбды — [&GridsShapeBounds]
304 Обновляет GridsShapeBounds операцией += с Shape.CalcBounds()
```

<a id="sym-1362729"></a>

## UWorldPartitionRuntimeHashSet::Draw2D::__anon1545c2d70802

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetDebugDraw.cpp, строка 326 · function

```
UWorldPartitionRuntimeHashSet::Draw2D::__anon1545c2d70802(const FVector2D& LocalWorldPos, bool bIsLocalWorldPos = true)
```

Лямбда AST · строки 326–329

```
325 Захват лямбды — [&]
327 Объявляет — FVector2D GlocalPos = bIsLocalWorldPos ? LocalWPToGlobal.TransformPoint(LocalWorldPos) : LocalWorldPos;
328 Возвращает (WorldToScreenScale * (GlocalPos - GridReferenceWorldPos)) + GridScreenOffset
```

<a id="sym-1362730"></a>

## UWorldPartitionRuntimeHashSet::Draw3D

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetDebugDraw.cpp, строка 371 · function

```
void UWorldPartitionRuntimeHashSet::Draw3D(const TArray<FWorldPartitionStreamingSource> & Sources) const
```

AST · строки 371–497

```
373 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionRuntimeHashSet::Draw3D)
375 Объявляет — const UWorldPartition* WorldPartition = GetOuterUWorldPartition();
376 Объявляет — const FTransform WorldPartitionTransform = WorldPartition->GetInstanceTransform();
377 Объявляет — const UWorld* OwningWorld = WorldPartition->GetWorld();
378 Объявляет — const UContentBundleManager* ContentBundleManager = OwningWorld->ContentBundleManager;
379 Объявляет — const EWorldPartitionRuntimeCellVisualizeMode VisualizeMode = GetStreamingCellVisualizeMode();
380 Объявляет — const TMap<FName, FColor> DataLayerDebugColors = GetDataLayerDebugColors(WorldPartition);
382 Объявляет — float DynamicLoadingRangeScale2D = 1.f;
383 Объявляет — float DynamicLoadingRangeScale3D = 1.f;
384 Ветка препроцессора — #if WITH_EDITOR
385   Если (UWorldPartitionSubsystem* WorldPartitionSubsystem = UWorld::GetSubsystem<UWorldPartitionSubsystem>(GetWorld()))
387     Объявляет — const FDynamicLoadingRangeScales& Scales = WorldPartitionSubsystem->GetDynamicLoadingRangeScales();
388     Записывает в DynamicLoadingRangeScale2D значение Scales.Scale2D
389     Записывает в DynamicLoadingRangeScale3D значение Scales.Scale3D
393 Объявляет — auto DebugDrawCell3D = [WorldPartitionTransform, OwningWorld, ContentBundleManager, VisualizeMode, &DataLayerDebugColors](UWorldPartitionRuntimeCell* Cell) { if (!IsDebugCellShown(Cell)) { return; } const FVector2D CellStreamingBoundsSize = FVector2D(Cell->GetStreamingBounds().GetSize()); const FVector2D CellStreamingBoundsMin = FVector2D(Cell->GetStreamingBounds().Min); float CellOpacity = 0.0f; TArray<FLinearColor> CellColors; switch (GShowRuntimeHashSetDebugDisplayMode) { case 0: case 3: CellColors.Add(Cell->GetDebugColor(VisualizeMode)); CellOpacity = 0.25f / FMath::Max<float>(GShowRuntimeHashSetDebugDisplayLevelCount, 1); break; case 1: if (DataLayerDebugColors.Num() && Cell->GetDataLayers().Num()) { for (const FName& DataLayer : Cell->GetDataLayers()) { CellColors.Add(DataLayerDebugColors[DataLayer]); } CellOpacity = 0.67f; } break; case 2: if (ContentBundleManager && Cell->GetContentBundleID().IsValid()) { if (const FContentBundleBase* ContentBundle = ContentBundleManager->GetContentBundle(OwningWorld, Cell->GetContentBundleID())) { check(ContentBundle->GetDescriptor()); CellColors.Add(ContentBundle->GetDescriptor()->GetDebugColor()); CellOpacity = 0.67f; } } break; } if (CellColors.IsEmpty()) { CellColors.Add(FLinearColor::White); CellOpacity = 0.1f; } // Draw Cell using its debug color const FBox Box(Cell->GetStreamingBounds()); const FVector BoxCenter(Box.GetCenter()); const FColor BoxColor(CellColors[0].CopyWithNewOpacity(CellOpacity).ToFColor(true)); const FVector CellPos = WorldPartitionTransform.TransformPosition(BoxCenter); DrawDebugBox(OwningWorld, CellPos, Box.GetExtent(), WorldPartitionTransform.GetRotation(), BoxColor.WithAlpha(255), false, -1.f, 0, 20.f); };
450 Вызывает ForEachStreamingData([this, &Sources, VisualizeMode, &DataLayerDebugColors, ContentBundleManager, OwningWorld, &WorldPartitionTransform, &DebugDrawCell3D, DynamicLoadingRangeScale2D, DynamicLoadingRangeScale3D](const FRuntimePartitionStreamingData& StreamingData) { if (StreamingData.SpatialIndex) { for (const FWorldPartitionStreamingSource& Source : Sources) { Source.ForEachShape(StreamingData.GetLoadingRange(), StreamingData.Name, false, [this, &StreamingData, VisualizeMode, &DataLayerDebugColors, ContentBundleManager, OwningWorld, &WorldPartitionTransform, &DebugDrawCell3D, &Source, DynamicLoadingRangeScale2D, DynamicLoadingRangeScale3D](const FSphericalSector& Shape) { auto ForEachIntersectingElement = [&]<typename ShapeType>(const ShapeType& InShape) { StreamingData.SpatialIndex.Get()->ForEachIntersectingElement(InShape, [this, VisualizeMode, &DataLayerDebugColors, ContentBundleManager, OwningWorld, &WorldPartitionTransform, &DebugDrawCell3D](UWorldPartitionRuntimeCell* Cell) { DebugDrawCell3D(Cell); }); }; float DynamicLoadingRangeScale = (Source.bForce2D) ? DynamicLoadingRangeScale2D : DynamicLoadingRangeScale3D; if (Shape.IsSphere()) { const FStaticSpatialIndex::FSphere Sphere(Shape.GetCenter(), Shape.GetRadius() * DynamicLoadingRangeScale); ForEachIntersectingElement(Sphere); } else { const FStaticSpatialIndex::FCone Cone(Shape.GetCenter(), Shape.GetAxis(), Shape.GetRadius() * DynamicLoadingRangeScale, Shape.GetAngle()); ForEachIntersectingElement(Cone); } }); } } if (StreamingData.SpatialIndex2D.IsValid()) { for (const FWorldPartitionStreamingSource& Source : Sources) { const bool bCalcBoundsIn2D = true; const FBox SourceBounds = Source.CalcBounds(StreamingData.GetLoadingRange() * DynamicLoadingRangeScale2D, StreamingData.Name, bCalcBoundsIn2D); const FBox2D SourceBounds2D(FVector2D(SourceBounds.Min.X, SourceBounds.Min.Y), FVector2D(SourceBounds.Max.X, SourceBounds.Max.Y)); StreamingData.SpatialIndex2D->ForEachIntersectingElement(SourceBounds2D, [&DebugDrawCell3D](UWorldPartitionRuntimeCell* Cell) { DebugDrawCell3D(Cell); }); } } return true; })
```

<a id="sym-1362731"></a>

## UWorldPartitionRuntimeHashSet::Draw3D::__anon1545c2d70902

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetDebugDraw.cpp, строка 394 · function

```
UWorldPartitionRuntimeHashSet::Draw3D::__anon1545c2d70902(UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 394–448

```
393 Захват лямбды — [WorldPartitionTransform, OwningWorld, ContentBundleManager, VisualizeMode, &DataLayerDebugColors]
395 Если (!IsDebugCellShown(Cell))
397   Завершает вызов без значения
400 Объявляет — const FVector2D CellStreamingBoundsSize = FVector2D(Cell->GetStreamingBounds().GetSize());
401 Объявляет — const FVector2D CellStreamingBoundsMin = FVector2D(Cell->GetStreamingBounds().Min);
403 Объявляет — float CellOpacity = 0.0f;
404 Объявляет — TArray<FLinearColor> CellColors;
406 Выбор ветви — switch (GShowRuntimeHashSetDebugDisplayMode)
408   Ветка 0
409   Ветка 3
410     Вызывает CellColors.Add(Cell->GetDebugColor(VisualizeMode))
411     Записывает в CellOpacity значение 0.25f / FMath::Max<float>(GShowRuntimeHashSetDebugDisplayLevelCount, 1)
412     Выходит из ближайшего цикла или switch — break;
413   Ветка 1
414     Если (DataLayerDebugColors.Num() && Cell->GetDataLayers().Num())
416       Перебор — for (const FName& DataLayer : Cell->GetDataLayers())
418         Вызывает CellColors.Add(DataLayerDebugColors[DataLayer])
420       Записывает в CellOpacity значение 0.67f
422     Выходит из ближайшего цикла или switch — break;
423   Ветка 2
424     Если (ContentBundleManager && Cell->GetContentBundleID().IsValid())
426       Если (const FContentBundleBase* ContentBundle = ContentBundleManager->GetContentBundle(OwningWorld, Cell->GetContentBundleID()))
428         Вызывает check(ContentBundle->GetDescriptor())
429         Вызывает CellColors.Add(ContentBundle->GetDescriptor()->GetDebugColor())
430         Записывает в CellOpacity значение 0.67f
433     Выходит из ближайшего цикла или switch — break;
436 Если (CellColors.IsEmpty())
438   Вызывает CellColors.Add(FLinearColor::White)
439   Записывает в CellOpacity значение 0.1f
443 Объявляет — const FBox Box(Cell->GetStreamingBounds());
444 Объявляет — const FVector BoxCenter(Box.GetCenter());
445 Объявляет — const FColor BoxColor(CellColors[0].CopyWithNewOpacity(CellOpacity).ToFColor(true));
446 Объявляет — const FVector CellPos = WorldPartitionTransform.TransformPosition(BoxCenter);
447 Вызывает DrawDebugBox(OwningWorld, CellPos, Box.GetExtent(), WorldPartitionTransform.GetRotation(), BoxColor.WithAlpha(255), false, -1.f, 0, 20.f)
```

<a id="sym-1362732"></a>

## UWorldPartitionRuntimeHashSet::Draw3D::__anon1545c2d70a02

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetDebugDraw.cpp, строка 451 · function

```
UWorldPartitionRuntimeHashSet::Draw3D::__anon1545c2d70a02(const FRuntimePartitionStreamingData& StreamingData)
```

Лямбда AST · строки 451–496

```
450 Захват лямбды — [this, &Sources, VisualizeMode, &DataLayerDebugColors, ContentBundleManager, OwningWorld, &WorldPartitionTransform, &DebugDrawCell3D, DynamicLoadingRangeScale2D, DynamicLoadingRangeScale3D]
452 Если (StreamingData.SpatialIndex)
454   Перебор — for (const FWorldPartitionStreamingSource& Source : Sources)
456     Вызывает Source.ForEachShape(StreamingData.GetLoadingRange(), StreamingData.Name, false, [this, &StreamingData, VisualizeMode, &DataLayerDebugColors, ContentBundleManager, OwningWorld, &WorldPartitionTransform, &DebugDrawCell3D, &Source, DynamicLoadingRangeScale2D, DynamicLoadingRangeScale3D](const FSphericalSector& Shape) { auto ForEachIntersectingElement = [&]<typename ShapeType>(const ShapeType& InShape) { StreamingData.SpatialIndex.Get()->ForEachIntersectingElement(InShape, [this, VisualizeMode, &DataLayerDebugColors, ContentBundleManager, OwningWorld, &WorldPartitionTransform, &DebugDrawCell3D](UWorldPartitionRuntimeCell* Cell) { DebugDrawCell3D(Cell); }); }; float DynamicLoadingRangeScale = (Source.bForce2D) ? DynamicLoadingRangeScale2D : DynamicLoadingRangeScale3D; if (Shape.IsSphere()) { const FStaticSpatialIndex::FSphere Sphere(Shape.GetCenter(), Shape.GetRadius() * DynamicLoadingRangeScale); ForEachIntersectingElement(Sphere); } else { const FStaticSpatialIndex::FCone Cone(Shape.GetCenter(), Shape.GetAxis(), Shape.GetRadius() * DynamicLoadingRangeScale, Shape.GetAngle()); ForEachIntersectingElement(Cone); } })
482 Если (StreamingData.SpatialIndex2D.IsValid())
484   Перебор — for (const FWorldPartitionStreamingSource& Source : Sources)
486     Объявляет — const bool bCalcBoundsIn2D = true;
487     Объявляет — const FBox SourceBounds = Source.CalcBounds(StreamingData.GetLoadingRange() * DynamicLoadingRangeScale2D, StreamingData.Name, bCalcBoundsIn2D);
488     Объявляет — const FBox2D SourceBounds2D(FVector2D(SourceBounds.Min.X, SourceBounds.Min.Y), FVector2D(SourceBounds.Max.X, SourceBounds.Max.Y));
489     Вызывает StreamingData.SpatialIndex2D->ForEachIntersectingElement(SourceBounds2D, [&DebugDrawCell3D](UWorldPartitionRuntimeCell* Cell) { DebugDrawCell3D(Cell); })
495 Возвращает true
```

<a id="sym-1362733"></a>

## UWorldPartitionRuntimeHashSet::Draw3D::__anon1545c2d70a02::__anon1545c2d70b02

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetDebugDraw.cpp, строка 457 · function

```
UWorldPartitionRuntimeHashSet::Draw3D::__anon1545c2d70a02::__anon1545c2d70b02(const FSphericalSector& Shape)
```

Лямбда AST · строки 457–478

```
456 Захват лямбды — [this, &StreamingData, VisualizeMode, &DataLayerDebugColors, ContentBundleManager, OwningWorld, &WorldPartitionTransform, &DebugDrawCell3D, &Source, DynamicLoadingRangeScale2D, DynamicLoadingRangeScale3D]
458 Объявляет — auto ForEachIntersectingElement = [&]<typename ShapeType>(const ShapeType& InShape) { StreamingData.SpatialIndex.Get()->ForEachIntersectingElement(InShape, [this, VisualizeMode, &DataLayerDebugColors, ContentBundleManager, OwningWorld, &WorldPartitionTransform, &DebugDrawCell3D](UWorldPartitionRuntimeCell* Cell) { DebugDrawCell3D(Cell); }); };
466 Объявляет — float DynamicLoadingRangeScale = (Source.bForce2D) ? DynamicLoadingRangeScale2D : DynamicLoadingRangeScale3D;
468 Если (Shape.IsSphere())
470   Объявляет — const FStaticSpatialIndex::FSphere Sphere(Shape.GetCenter(), Shape.GetRadius() * DynamicLoadingRangeScale);
471   Вызывает ForEachIntersectingElement(Sphere)
473 Иначе
475   Объявляет — const FStaticSpatialIndex::FCone Cone(Shape.GetCenter(), Shape.GetAxis(), Shape.GetRadius() * DynamicLoadingRangeScale, Shape.GetAngle());
476   Вызывает ForEachIntersectingElement(Cone)
```

<a id="sym-1362734"></a>

## UWorldPartitionRuntimeHashSet::Draw3D::__anon1545c2d70a02::__anon1545c2d70b02::__anon1545c2d70c02

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetDebugDraw.cpp, строка 461 · function

```
UWorldPartitionRuntimeHashSet::Draw3D::__anon1545c2d70a02::__anon1545c2d70b02::__anon1545c2d70c02(UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 461–463

```
460 Захват лямбды — [this, VisualizeMode, &DataLayerDebugColors, ContentBundleManager, OwningWorld, &WorldPartitionTransform, &DebugDrawCell3D]
462 Вызывает DebugDrawCell3D(Cell)
```

<a id="sym-1362735"></a>

## UWorldPartitionRuntimeHashSet::Draw3D::__anon1545c2d70a02::__anon1545c2d70d02

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetDebugDraw.cpp, строка 490 · function

```
UWorldPartitionRuntimeHashSet::Draw3D::__anon1545c2d70a02::__anon1545c2d70d02(UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 490–492

```
489 Захват лямбды — [&DebugDrawCell3D]
491 Вызывает DebugDrawCell3D(Cell)
```

<a id="sym-1362736"></a>

## UWorldPartitionRuntimeHashSet::ContainsRuntimeHash

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetDebugDraw.cpp, строка 499 · function

```
bool UWorldPartitionRuntimeHashSet::ContainsRuntimeHash(const FString & Name) const
```

AST · строки 499–507

```
501 Объявляет — const FRuntimePartitionDesc* FoundRuntimePartitionDesc = RuntimePartitions.FindByPredicate([&Name](const FRuntimePartitionDesc& RuntimePartitionDesc) { return RuntimePartitionDesc.Name.ToString().Equals(Name, ESearchCase::IgnoreCase); });
506 Возвращает FoundRuntimePartitionDesc != nullptr
```

<a id="sym-1362737"></a>

## UWorldPartitionRuntimeHashSet::ContainsRuntimeHash::__anon1545c2d70e02

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetDebugDraw.cpp, строка 502 · function

```
UWorldPartitionRuntimeHashSet::ContainsRuntimeHash::__anon1545c2d70e02(const FRuntimePartitionDesc& RuntimePartitionDesc)
```

Лямбда AST · строки 502–504

```
501 Захват лямбды — [&Name]
503 Возвращает RuntimePartitionDesc.Name.ToString().Equals(Name, ESearchCase::IgnoreCase)
```

<a id="sym-1362738"></a>

## FHLODStreamingGenerationContext::FHLODStreamingGenerationContext

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 42 · function

```
FHLODStreamingGenerationContext::FHLODStreamingGenerationContext()
```

AST · строки 42–44

```
43 Инициализирует — : WorldBounds(ForceInit)
44 Пустое тело функции.
```

<a id="sym-1362739"></a>

## FHLODStreamingGenerationContext::GetWorldBounds

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 46 · function

```
FBox FHLODStreamingGenerationContext::GetWorldBounds() const
```

AST · строки 46–49

```
48 Возвращает WorldBounds
```

<a id="sym-1362740"></a>

## FHLODStreamingGenerationContext::GetActorSetContainerForContextBaseContainerInstance

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 51 · function

```
const FActorSetContainerInstance * FHLODStreamingGenerationContext::GetActorSetContainerForContextBaseContainerInstance() const
```

Применяет унарный оператор & к ActorSetContainerInstance и возвращает результат.

AST · строки 51–54

```
53 Возвращает &ActorSetContainerInstance
```

<a id="sym-1362741"></a>

## FHLODStreamingGenerationContext::ForEachActorSetInstance

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 56 · function

```
void FHLODStreamingGenerationContext::ForEachActorSetInstance(TFunctionRef<void (const FActorSetInstance &)> Func) const
```

AST · строки 56–62

```
58 Перебор — for (const FActorSetInstance& ActorSetInstance : ActorSetInstanceList)
60   Вызывает Func(ActorSetInstance)
```

<a id="sym-1362742"></a>

## FHLODStreamingGenerationContext::ForEachActorSetContainerInstance

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 64 · function

```
void FHLODStreamingGenerationContext::ForEachActorSetContainerInstance(TFunctionRef<void (const FActorSetContainerInstance &)> Func) const
```

Передаёт управление Func с аргументами ActorSetContainerInstance. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает Func(ActorSetContainerInstance)
```

<a id="sym-1362743"></a>

## PrivateUtils::GameTick

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 77 · function

```
void PrivateUtils::GameTick(UWorld * InWorld)
```

AST · строки 77–93

```
79 Объявляет — static int32 TickRendering = 0;
80 Объявляет — static const int32 FlushRenderingFrequency = 256;
83 Если (FWorldPartitionHelpers::ShouldCollectGarbage())
85   Вызывает FWorldPartitionHelpers::DoCollectGarbage()
89 Если (((++TickRendering % FlushRenderingFrequency) == 0) && IsAllowCommandletRendering())
91   Вызывает FWorldPartitionHelpers::FakeEngineTick(InWorld)
```

<a id="sym-1362744"></a>

## PrivateUtils::SavePackage

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 94 · function

```
void PrivateUtils::SavePackage(UPackage * Package,ISourceControlHelper * SourceControlHelper)
```

AST · строки 94–114

```
96 Если (SourceControlHelper)
98   Вызывает SourceControlHelper->Save(Package)
100 Иначе
102   Вызывает Package->MarkAsFullyLoaded()
104   Объявляет — FPackagePath PackagePath = FPackagePath::FromPackageNameChecked(Package->GetName());
105   Объявляет — const FString PackageFileName = PackagePath.GetLocalFullPath();
106   Объявляет — FSavePackageArgs SaveArgs;
107   Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
108   Если (!UPackage::SavePackage(Package, nullptr, *PackageFileName, SaveArgs))
110     Вызывает UE_LOGF(LogWorldPartition, Error, "Error saving package %ls.", *Package->GetName())
111     Вызывает check(0)
```

<a id="sym-1362745"></a>

## PrivateUtils::SavePackages

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 116 · function

```
void PrivateUtils::SavePackages(const TArray<UPackage * > & Packages,ISourceControlHelper * SourceControlHelper)
```

AST · строки 116–129

```
118 Если (SourceControlHelper)
120   Вызывает SourceControlHelper->Save(Packages)
122 Иначе
124   Перебор — for (UPackage* Package : Packages)
126     Вызывает SavePackage(Package, SourceControlHelper)
```

<a id="sym-1362746"></a>

## PrivateUtils::DeletePackage

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 131 · function

```
void PrivateUtils::DeletePackage(const FString & PackageName,ISourceControlHelper * SourceControlHelper)
```

AST · строки 131–144

```
133 Объявляет — FPackagePath PackagePath = FPackagePath::FromPackageNameChecked(PackageName);
134 Объявляет — const FString PackageFileName = PackagePath.GetLocalFullPath();
136 Если (SourceControlHelper)
138   Вызывает SourceControlHelper->Delete(PackageFileName)
140 Иначе
142   Вызывает FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*PackageFileName)
```

<a id="sym-1362747"></a>

## PrivateUtils::DeletePackages

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 146 · function

```
void PrivateUtils::DeletePackages(const TArray<FString> & PackageNames,ISourceControlHelper * SourceControlHelper)
```

AST · строки 146–167

```
148 Объявляет — TArray<FString> PackagesFullPaths;
150 Вызывает Algo::Transform(PackageNames, PackagesFullPaths, [](const FString& PackageName) { FPackagePath PackagePath = FPackagePath::FromPackageNameChecked(PackageName); return PackagePath.GetLocalFullPath(); })
156 Если (SourceControlHelper)
158   Вызывает SourceControlHelper->Delete(PackagesFullPaths)
160 Иначе
162   Перебор — for (const FString& PackageFullPath : PackagesFullPaths)
164     Вызывает FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*PackageFullPath)
```

<a id="sym-1362748"></a>

## PrivateUtils::DeletePackages::__anonbfaf9e750102

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 151 · function

```
PrivateUtils::DeletePackages::__anonbfaf9e750102(const FString& PackageName)
```

Лямбда AST · строки 151–154

```
150 Захват лямбды — []
152 Объявляет — FPackagePath PackagePath = FPackagePath::FromPackageNameChecked(PackageName);
153 Возвращает PackagePath.GetLocalFullPath()
```

<a id="sym-1362749"></a>

## PrivateUtils::DeletePackage

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 169 · function

```
void PrivateUtils::DeletePackage(UPackage * Package,ISourceControlHelper * SourceControlHelper)
```

AST · строки 169–179

```
171 Если (SourceControlHelper)
173   Вызывает SourceControlHelper->Delete(Package)
175 Иначе
177   Вызывает DeletePackage(Package->GetName(), SourceControlHelper)
```

<a id="sym-1362750"></a>

## PrivateUtils::DeletePackages

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 181 · function

```
void PrivateUtils::DeletePackages(const TArray<UPackage * > & Packages,ISourceControlHelper * SourceControlHelper)
```

AST · строки 181–194

```
183 Если (SourceControlHelper)
185   Вызывает SourceControlHelper->Delete(Packages)
187 Иначе
189   Перебор — for (UPackage* Package : Packages)
191     Вызывает DeletePackage(Package, SourceControlHelper)
```

<a id="sym-1362751"></a>

## PrivateUtils::DeletePackage

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 196 · function

```
void PrivateUtils::DeletePackage(UWorldPartition * WorldPartition,const FWorldPartitionHandle & Handle,ISourceControlHelper * SourceControlHelper)
```

AST · строки 196–208

```
198 Если (Handle.IsLoaded())
200   Вызывает DeletePackage(Handle.GetActor()->GetPackage(), SourceControlHelper)
201   Вызывает WorldPartition->OnPackageDeleted(Handle.GetActor()->GetPackage())
203 Иначе
205   Вызывает DeletePackage(Handle->GetActorPackage().ToString(), SourceControlHelper)
206   Вызывает WorldPartition->RemoveActor(Handle->GetGuid())
```

<a id="sym-1362752"></a>

## PrivateUtils::DeletePackages

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 210 · function

```
void PrivateUtils::DeletePackages(UWorldPartition * WorldPartition,const TArray<FWorldPartitionHandle> & Handles,ISourceControlHelper * SourceControlHelper)
```

AST · строки 210–247

```
212 Объявляет — TArray<UPackage*> LoadedPackagesToDelete;
213 Объявляет — TArray<FString> UnloadedPackagesToDelete;
214 Объявляет — TArray<FGuid> UnloadedActorsToRemove;
216 Перебор — for (const FWorldPartitionHandle& Handle : Handles)
218   Если (Handle.IsLoaded())
220     Вызывает LoadedPackagesToDelete.Add(Handle.GetActor()->GetPackage())
222   Иначе
224     Вызывает UnloadedPackagesToDelete.Add(Handle->GetActorPackage().ToString())
225     Вызывает UnloadedActorsToRemove.Add(Handle->GetGuid())
228 Вызывает check(UnloadedPackagesToDelete.Num() == UnloadedActorsToRemove.Num())
230 Если (LoadedPackagesToDelete.Num())
232   Вызывает DeletePackages(LoadedPackagesToDelete, SourceControlHelper)
233   Перебор — for (UPackage* Package : LoadedPackagesToDelete)
235     Вызывает WorldPartition->OnPackageDeleted(Package)
239 Если (UnloadedPackagesToDelete.Num())
241   Вызывает DeletePackages(UnloadedPackagesToDelete, SourceControlHelper)
242   Перебор — for (const FGuid& ActorGuid : UnloadedActorsToRemove)
244     Вызывает WorldPartition->RemoveActor(ActorGuid)
```

<a id="sym-1362753"></a>

## UWorldPartitionRuntimeHashSet::SupportsHLODs

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 250 · function

```
bool UWorldPartitionRuntimeHashSet::SupportsHLODs() const
```

AST · строки 250–264

```
252 Перебор — for (const FRuntimePartitionDesc& RuntimePartitionDesc : RuntimePartitions)
254   Если (RuntimePartitionDesc.MainLayer)
256     Если (RuntimePartitionDesc.MainLayer->SupportsHLODs())
258       Возвращает true
263 Возвращает false
```

<a id="sym-1362754"></a>

## UWorldPartitionRuntimeHashSet::SetupHLODActors

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 266 · function

```
bool UWorldPartitionRuntimeHashSet::SetupHLODActors(const IStreamingGenerationContext * StreamingGenerationContext,const UWorldPartition::FSetupHLODActorsParams & Params) const
```

AST · строки 266–718

```
268 Объявляет — IWorldPartitionHLODUtilitiesModule* WPHLODUtilitiesModule = FModuleManager::Get().LoadModulePtr<IWorldPartitionHLODUtilitiesModule>("WorldPartitionHLODUtilities");
269 Объявляет — IWorldPartitionHLODUtilities* WPHLODUtilities = WPHLODUtilitiesModule != nullptr ? WPHLODUtilitiesModule->GetUtilities() : nullptr;
270 Если (WPHLODUtilities == nullptr)
272   Вызывает UE_LOGF(LogWorldPartition, Error, "%s requires plugin 'World Partition HLOD Utilities'.", __FUNCTION__)
273   Возвращает false
276 Объявляет — UWorldPartition* WorldPartition = GetOuterUWorldPartition();
277 Объявляет — const UDataLayerManager* DataLayerManager = WorldPartition->GetDataLayerManager();
278 Объявляет — IStreamingGenerationContext::FActorSetContainerInstance* BaseActorSetContainerInstance = const_cast<IStreamingGenerationContext::FActorSetContainerInstance*>(StreamingGenerationContext->GetActorSetContainerForContextBaseContainerInstance());
279 Объявляет — const FStreamingGenerationContainerInstanceCollection* BaseContainerInstanceCollection = BaseActorSetContainerInstance->ContainerInstanceCollection;
282 Объявляет — FHLODCreationContext HLODCreationContext;
283 Объявляет — TSet<FGuid> ContentBundleGuids;
284 Вызывает BaseContainerInstanceCollection->ForEachActorDescContainerInstance([&HLODCreationContext, &ContentBundleGuids, WorldPartition](const UActorDescContainerInstance* ActorDescContainerInstance) { ContentBundleGuids.Add(ActorDescContainerInstance->GetContentBundleGuid()); for (UActorDescContainerInstance::TConstIterator<AWorldPartitionHLOD> HLODIterator(ActorDescContainerInstance); HLODIterator; ++HLODIterator) { FWorldPartitionHandle HLODActorHandle(WorldPartition, HLODIterator->GetGuid()); HLODCreationContext.HLODActorDescs.Emplace(HLODIterator->GetActorName(), MoveTemp(HLODActorHandle)); } })
294 Объявляет — TArray<TUniquePtr<FWorldPartitionActorDesc> > UnsavedHLODActorDescs;
295 Объявляет — TArray<TUniquePtr<FWorldPartitionActorDescInstance> > UnsavedHLODActorDescInstances;
297 Если (Params.bConsiderUnsavedHLODActors)
299   Цикл — for (TActorIterator<AWorldPartitionHLOD> It(WorldPartition->GetWorld()); It; ++It)
301     Если (!HLODCreationContext.HLODActorDescs.Contains(It->GetFName()))
303       Вызывает HLODCreationContext.UnsavedHLODActors.Emplace(It->GetFName(), *It)
308 Объявляет — TUniquePtr<IStreamingGenerationContext> CurrentHLODStreamingGenerationContext = MakeUnique<FStreamingGenerationContextProxy>(StreamingGenerationContext);
310 Объявляет — TArray<UPackage*> PackagesToSave;
311 Объявляет — TArray<FWorldPartitionReference> ActorsToSaveReferences;
313 Объявляет — int32 HLODLevel = 0;
314 Цикл с условием — while (CurrentHLODStreamingGenerationContext)
316   Объявляет — UWorld* StandaloneHLODWorld = nullptr;
317   Если (WorldPartition->HasStandaloneHLOD())
319     Объявляет — UWorld* SourceWorld = WorldPartition->GetWorld();
321     Объявляет — FString FolderPath, PackagePrefix;
322     Вызывает UWorldPartitionStandaloneHLODSubsystem::GetStandaloneHLODFolderPathAndPackagePrefix(SourceWorld->GetPackage()->GetName(), FolderPath, PackagePrefix)
323     Объявляет — FString LODLevelPackageName = FString::Printf(TEXT("%s/%s%d"), *FolderPath, *PackagePrefix, HLODLevel);
325     Объявляет — UPackage* LODPackage = LoadWorldPackageForEditor(LODLevelPackageName, EWorldType::Editor, LOAD_NoWarn);
326     Если (!LODPackage)
328       Записывает в LODPackage значение CreatePackage(*LODLevelPackageName)
330     Вызывает LODPackage->FullyLoad()
331     Вызывает LODPackage->Modify()
333     Записывает в StandaloneHLODWorld значение UWorld::FindWorldInPackage(LODPackage)
334     Если (!StandaloneHLODWorld)
337       Объявляет — UWorld::InitializationValues IVS;
338       Вызывает IVS.RequiresHitProxies(false)
339       Вызывает IVS.ShouldSimulatePhysics(false)
340       Вызывает IVS.EnableTraceCollision(false)
341       Вызывает IVS.CreateNavigation(false)
342       Вызывает IVS.CreateAISystem(false)
343       Вызывает IVS.AllowAudioPlayback(false)
344       Вызывает IVS.CreatePhysicsScene(true)
345       Вызывает IVS.CreateWorldPartition(true)
347       Записывает в StandaloneHLODWorld значение UWorld::CreateWorld(EWorldType::Editor, false, FPackageName::GetShortFName(LODPackage->GetFName()), LODPackage, false, /*InFeatureLevel=*/ERHIFeatureLevel::Num, &IVS, /*bInSkipInitWorld=*/ true)
348       Вызывает StandaloneHLODWorld->SetFlags(RF_Public | RF_Standalone)
350       Объявляет — UWorldPartition* StandaloneHLODWorldPartition = StandaloneHLODWorld->GetWorldPartition();
351       Вызывает StandaloneHLODWorldPartition->SetIsStandaloneHLODWorld(true)
352       Вызывает StandaloneHLODWorldPartition->SetDefaultHLODLayer(nullptr)
355       Если (!StandaloneHLODWorldPartition->RuntimeHash->CopyGridSetupFrom(WorldPartition->RuntimeHash))
357         Вызывает UE_LOGF(LogWorldPartition, Warning, "Standalone HLOD World Init - failed to copy grid setup from the source world")
361       Объявляет — UPackage* WorldDataLayersPackage = StandaloneHLODWorld->PersistentLevel->GetWorldDataLayers()->GetPackage();
362       Вызывает PrivateUtils::SavePackage(WorldDataLayersPackage, Params.SourceControlHelper)
364       Вызывает PrivateUtils::SavePackage(LODPackage, Params.SourceControlHelper)
367     Объявляет — UWorldPartition* StandaloneHLODWorldPartition = StandaloneHLODWorld->GetWorldPartition();
369     Если (!StandaloneHLODWorldPartition->IsInitialized())
371       Вызывает StandaloneHLODWorldPartition->Initialize(StandaloneHLODWorld, FTransform::Identity)
375     Если (StandaloneHLODWorld->PersistentLevel->IsUsingActorFolders())
377       Если (!StandaloneHLODWorld->PersistentLevel->LoadedExternalActorFolders.IsEmpty())
379         Записывает в StandaloneHLODWorld->PersistentLevel->bFixupActorFoldersAtLoad значение false
380         Вызывает StandaloneHLODWorld->PersistentLevel->FixupActorFolders()
385     Объявляет — bool bDataLayersChanged = false;
386     Вызывает SourceWorld->GetWorldDataLayers()->ForEachDataLayerInstance([StandaloneHLODWorld, &bDataLayersChanged](UDataLayerInstance* DataLayer) { if (DataLayer->IsA<UDataLayerInstanceWithAsset>() && StandaloneHLODWorld->GetWorldDataLayers()->GetDataLayerInstance(DataLayer->GetAsset()) == nullptr) { StandaloneHLODWorld->GetWorldDataLayers()->CreateDataLayer<UDataLayerInstanceWithAsset>(DataLayer->GetAsset()); bDataLayersChanged = true; } return true; })
395     Если (bDataLayersChanged)
397       Объявляет — UPackage* WorldDataLayersPackage = StandaloneHLODWorld->PersistentLevel->GetWorldDataLayers()->GetPackage();
398       Вызывает PrivateUtils::SavePackage(WorldDataLayersPackage, Params.SourceControlHelper)
402     Вызывает Params.OutAdditionalWorldPartitionsForStandaloneHLOD.AddUnique(StandaloneHLODWorldPartition)
404     Вызывает StandaloneHLODWorldPartition->ForEachActorDescContainerInstance([&HLODCreationContext, &ContentBundleGuids, StandaloneHLODWorldPartition](const UActorDescContainerInstance* ActorDescContainerInstance) { if (ContentBundleGuids.Contains(ActorDescContainerInstance->GetContentBundleGuid())) { for (FActorDescContainerInstanceCollection::TIterator<AWorldPartitionHLOD> HLODIterator(StandaloneHLODWorldPartition); HLODIterator; ++HLODIterator) { FWorldPartitionHandle HLODActorHandle(StandaloneHLODWorldPartition, HLODIterator->GetGuid()); HLODCreationContext.HLODActorDescs.Emplace(HLODIterator->GetActorName(), MoveTemp(HLODActorHandle)); } } })
418   Объявляет — FGCObjectScopeGuard StandaloneHLODWorldGuard(StandaloneHLODWorld);
420   Объявляет — TMap<URuntimePartition*, TArray<URuntimePartition::FCellDescInstance>> RuntimePartitionsStreamingDescs;
421   Вызывает GenerateRuntimePartitionsStreamingDescs(CurrentHLODStreamingGenerationContext.Get(), RuntimePartitionsStreamingDescs)
423   Объявляет — int32 NumNextLayerHLODActors = 0;
424   Объявляет — TArray<FGuid> HLODActorGuids;
425   Перебор — for (auto& [RuntimePartition, CellDescInstances] : RuntimePartitionsStreamingDescs)
427     Объявляет — int32 CellDescInstanceIndex = 0;
428     Перебор — for (URuntimePartition::FCellDescInstance& CellDescInstance : CellDescInstances)
431       Если (!CellDescInstance.bIsSpatiallyLoaded)
433         Переходит к следующей итерации — continue;
436       Объявляет — const FCellUniqueId CellUniqueId = GetCellUniqueId(CellDescInstance);
438       Вызывает UE_LOGF(LogWorldPartition, Display, "[%d / %d] %ls %ls...", ++CellDescInstanceIndex, CellDescInstances.Num(), *LOCTEXT("ProcessingCell", "Processing cell").ToString(), *CellUniqueId.Name)
440       Объявляет — TArray<IStreamingGenerationContext::FActorInstance> ActorInstances;
441       Перебор — for (const IStreamingGenerationContext::FActorSetInstance* ActorSetInstance : CellDescInstance.ActorSetInstances)
443         Вызывает ActorSetInstance->ForEachActor([this, ActorSetInstance, &ActorInstances](const FGuid& ActorGuid) { ActorInstances.Emplace(ActorGuid, ActorSetInstance); })
450       Вызывает PrivateUtils::GameTick(WorldPartition->GetWorld())
453       Объявляет — FName ActorsRuntimeGrid = ActorInstances[0].ActorSetInstance->RuntimeGrid;
454       Объявляет — const URuntimePartition* MainRuntimePartition = ResolveRuntimePartition(ActorsRuntimeGrid, /*bMainPartitionLayer*/ true);
455       Вызывает check(MainRuntimePartition)
458       Объявляет — auto GetHLODRuntimeGrid = [this, MainRuntimePartition](const UHLODLayer* InHLODLayer) -> FName { const URuntimePartition* HLODRuntimePartition = ResolveRuntimePartitionForHLODLayer(MainRuntimePartition->Name, InHLODLayer); if (!HLODRuntimePartition) { return NAME_None; } if (HLODRuntimePartition->IsA<URuntimePartitionPersistent>()) { return NAME_None; } return FName(*FString::Printf(TEXT("%s:%s"), *MainRuntimePartition->Name.ToString(), *HLODRuntimePartition->Name.ToString())); };
474       Объявляет — FHLODCreationParams HLODCreationParams;
475       Записывает в HLODCreationParams.WorldPartition значение WorldPartition
476       Записывает в HLODCreationParams.TargetWorld значение WorldPartition->GetWorld()
477       Записывает в HLODCreationParams.CellName значение CellUniqueId.Name
478       Записывает в HLODCreationParams.CellGuid значение CellUniqueId.Guid
479       Записывает в HLODCreationParams.GetRuntimeGrid значение GetHLODRuntimeGrid
480       Записывает в HLODCreationParams.HLODLevel значение HLODLevel
481       Записывает в HLODCreationParams.MinVisibleDistance значение RuntimePartition->LoadingRange
482       Записывает в HLODCreationParams.ContentBundleGuid значение CellDescInstance.ContentBundleID
483       Записывает в HLODCreationParams.DataLayerInstances значение CellDescInstance.DataLayerInstances
484       Записывает в HLODCreationParams.bIsStandalone значение false
485       Записывает в HLODCreationParams.Filters значение Params.Filters
487       Если (WorldPartition->HasStandaloneHLOD())
489         Записывает в HLODCreationParams.TargetWorld значение StandaloneHLODWorld
490         Записывает в HLODCreationParams.bIsStandalone значение true
493         Вызывает HLODCreationParams.DataLayerInstances.Empty()
494         Перебор — for (const UDataLayerInstance* DataLayerInstance : CellDescInstance.DataLayerInstances)
496           Если (const UDataLayerInstanceWithAsset* DataLayerInstanceWithAsset = Cast<UDataLayerInstanceWithAsset>(DataLayerInstance))
498             Если (const UDataLayerAsset* DataLayerAsset = DataLayerInstanceWithAsset->GetAsset())
500               Если (const UDataLayerInstance* StandaloneHLODWorldDataLayerInstance = StandaloneHLODWorld->GetWorldDataLayers()->GetDataLayerInstance(DataLayerAsset))
502                 Вызывает HLODCreationParams.DataLayerInstances.Add(StandaloneHLODWorldDataLayerInstance)
504               Иначе
506                 Вызывает UE_LOGF(LogWorldPartition, Log, "Couldn't find data layer %ls in Standalone HLOD world", *DataLayerInstanceWithAsset->GetDataLayerFullName())
512         Объявляет — UWorld* SourceWorld = WorldPartition->GetWorld();
514         Если (WorldPartition->ShouldExternalizeHLODAssets())
516           Объявляет — FString FolderPath, PackagePrefix;
517           Вызывает UWorldPartitionStandaloneHLODSubsystem::GetStandaloneHLODFolderPathAndPackagePrefix(SourceWorld->GetPackage()->GetName(), FolderPath, PackagePrefix)
518           Записывает в HLODCreationParams.HLODResourcesFolder значение FName(FString::Printf(TEXT("%s/Resources/%s%d/"), *FolderPath, *PackagePrefix, HLODLevel))
522       Объявляет — TArray<AWorldPartitionHLOD*> CellHLODActors = WPHLODUtilities->CreateHLODActors(HLODCreationContext, HLODCreationParams, ActorInstances);
524       Если (!CellHLODActors.IsEmpty())
526         Перебор — for (AWorldPartitionHLOD* CellHLODActor : CellHLODActors)
528           Объявляет — FGuid ActorGuid = CellHLODActor->GetActorGuid();
530           Объявляет — UPackage* CellHLODActorPackage = CellHLODActor->GetPackage();
531           Если (CellHLODActorPackage->HasAnyPackageFlags(PKG_NewlyCreated))
534             Вызывает HLODCreationContext.ActorReferences.Emplace(WorldPartition, CellHLODActor->GetActorGuid())
537           Вызывает HLODActorGuids.Add(ActorGuid)
538           Обновляет NumNextLayerHLODActors операцией += с CellHLODActor->GetHLODLayer() ? 1 : 0
541         Если (!Params.bReportOnly && Params.bSaveActors)
543           Перебор — for (AWorldPartitionHLOD* CellHLODActor : CellHLODActors)
545             Если (CellHLODActor->GetPackage()->IsDirty())
547               Вызывает PackagesToSave.Add(CellHLODActor->GetPackage())
548               Вызывает ActorsToSaveReferences.Emplace(WorldPartition, CellHLODActor->GetActorGuid())
555       Вызывает HLODCreationContext.ActorReferences.Empty()
559   Если (PackagesToSave.Num() > 0)
561     Вызывает PrivateUtils::SavePackages(PackagesToSave, Params.SourceControlHelper)
562     Вызывает PackagesToSave.Empty()
564   Вызывает ActorsToSaveReferences.Empty()
566   Вызывает CurrentHLODStreamingGenerationContext.Reset()
569   Если (NumNextLayerHLODActors)
571     Объявляет — TMap<FGuid, TWeakObjectPtr<AWorldPartitionHLOD> > UnsavedHLODActors;
572     Если (Params.bConsiderUnsavedHLODActors)
574       Цикл — for (TActorIterator<AWorldPartitionHLOD> It(WorldPartition->GetWorld()); It; ++It)
576         Если (It->GetPackage() && It->GetPackage()->IsDirty())
578           Вызывает UnsavedHLODActors.Add(It->GetActorGuid(), *It)
583     Записывает в CurrentHLODStreamingGenerationContext значение MakeUnique<FHLODStreamingGenerationContext>()
584     Объявляет — FHLODStreamingGenerationContext* HLODStreamingGenerationContext = (FHLODStreamingGenerationContext*)CurrentHLODStreamingGenerationContext.Get();
586     Вызывает HLODStreamingGenerationContext->ActorSetInstanceList.Reserve(HLODActorGuids.Num())
587     Записывает в HLODStreamingGenerationContext->ActorSetContainerInstance.ActorDescViewMap значение &HLODStreamingGenerationContext->ActorDescViewMap
589     Объявляет — UWorldPartition* CurrentWorldPartition = nullptr;
590     Если (WorldPartition->HasStandaloneHLOD())
592       Записывает в CurrentWorldPartition значение StandaloneHLODWorld->GetWorldPartition()
593       Записывает в DataLayerManager значение CurrentWorldPartition->GetDataLayerManager()
595     Иначе
597       Записывает в CurrentWorldPartition значение WorldPartition
600     Вызывает UE_LOGF(LogWorldPartition, Log, "%ls", *LOCTEXT("CreatingHLODContext:", "Creating HLOD context:").ToString())
601     Перебор — for (const FGuid& HLODActorGuid : HLODActorGuids)
603       Объявляет — FWorldPartitionActorDescInstance* HLODActorDescInstance = nullptr;
604       Если (Params.bConsiderUnsavedHLODActors)
606         Если (TWeakObjectPtr<AWorldPartitionHLOD>* UnsavedHLODActorPtr = UnsavedHLODActors.Find(HLODActorGuid))
608           Если (AWorldPartitionHLOD* UnsavedHLODActor = UnsavedHLODActorPtr->Get())
610             Если (UActorDescContainerInstance* HandlingContainer = const_cast<UActorDescContainerInstance*>(BaseContainerInstanceCollection->FindHandlingContainerInstance(UnsavedHLODActor).Get()))
612               Объявляет — TUniquePtr<FWorldPartitionActorDesc>& UnsavedHLODActorDesc = UnsavedHLODActorDescs.Add_GetRef(UnsavedHLODActor->CreateActorDesc());
613               Объявляет — TUniquePtr<FWorldPartitionActorDescInstance>& UnsavedHLODActorDescInstance = UnsavedHLODActorDescInstances.Add_GetRef(MakeUnique<FWorldPartitionActorDescInstance>(HandlingContainer, UnsavedHLODActorDesc.Get()));
614               Вызывает DataLayerManager->ResolveActorDescInstanceDataLayers(UnsavedHLODActorDescInstance.Get())
616               Записывает в HLODActorDescInstance значение UnsavedHLODActorDescInstance.Get()
622       Если (!HLODActorDescInstance)
624         Записывает в HLODActorDescInstance значение CurrentWorldPartition->GetActorDescInstance(HLODActorGuid)
626       Вызывает check(HLODActorDescInstance)
628       Объявляет — FStreamingGenerationActorDescView* HLODActorDescView = HLODStreamingGenerationContext->ActorDescViewMap.Emplace(HLODActorDescInstance);
629       Обновляет HLODStreamingGenerationContext->WorldBounds операцией += с HLODActorDescView->GetRuntimeBounds()
632       Объявляет — IStreamingGenerationContext::FActorSet* ActorSet = HLODStreamingGenerationContext->ActorSetContainerInstance.ActorSets.Emplace_GetRef(MakeUnique<IStreamingGenerationContext::FActorSet>()).Get();
633       Вызывает ActorSet->Actors.Add(HLODActorDescView->GetGuid())
635       Объявляет — IStreamingGenerationContext::FActorSetInstance& ActorSetInstance = HLODStreamingGenerationContext->ActorSetInstanceList.Emplace_GetRef();
637       Записывает в ActorSetInstance.Bounds значение HLODActorDescView->GetRuntimeBounds()
638       Записывает в ActorSetInstance.RuntimeGrid значение HLODActorDescView->GetRuntimeGrid()
639       Записывает в ActorSetInstance.bIsSpatiallyLoaded значение HLODActorDescView->GetIsSpatiallyLoaded()
640       Записывает в ActorSetInstance.ContentBundleID значение BaseContainerInstanceCollection->GetContentBundleGuid()
641       Записывает в ActorSetInstance.ActorSetContainerInstance значение &HLODStreamingGenerationContext->ActorSetContainerInstance
642       Записывает в ActorSetInstance.ActorSet значение ActorSet
644       Объявляет — FDataLayerInstanceNames RuntimeDataLayerInstanceNames;
645       Если (FDataLayerUtils::ResolveRuntimeDataLayerInstanceNames(DataLayerManager, *HLODActorDescView, *BaseActorSetContainerInstance->DataLayerResolvers, RuntimeDataLayerInstanceNames))
647         Вызывает HLODActorDescView->SetRuntimeDataLayerInstanceNames(RuntimeDataLayerInstanceNames)
648         Записывает в ActorSetInstance.DataLayers значение DataLayerManager->GetRuntimeDataLayerInstances(RuntimeDataLayerInstanceNames.ToArray())
651       Вызывает UE_LOGF(LogWorldPartition, Log, "\t- %ls", *HLODActorDescInstance->ToString())
654     Операция — HLODLevel++
659 Если (!Params.bReportOnly)
661   Объявляет — TArray<UPackage*> PackagesToDelete;
662   Объявляет — TArray<FWorldPartitionHandle> ActorHandlesToDelete;
664   Перебор — for (const auto& HLODActorPair : HLODCreationContext.HLODActorDescs)
666     Вызывает check(HLODActorPair.Value.IsValid())
668     Объявляет — FHLODCreationFilterContext FilterContext;
669     Записывает в FilterContext.Bounds значение HLODActorPair.Value->GetRuntimeBounds()
670     Объявляет — const bool bPassesAllFilters = UE::HLOD::CreationFilter::PassesFilters(Params.Filters, FilterContext);
672     Если (bPassesAllFilters)
674       Если (Params.bSaveActors)
676         Если (WorldPartition->ShouldExternalizeHLODAssets())
678           Объявляет — FWorldPartitionReference HLODActorRef = HLODActorPair.Value.ToReference();
679           Если (AWorldPartitionHLOD* HLODActor = CastChecked<AWorldPartitionHLOD>(HLODActorRef.GetActor()))
681             Если (UPackage* HLODResourcesPackage = HLODActor->GetHLODResourcesPackage())
683               Если (HLODResourcesPackage != HLODActor->GetPackage())
685                 Вызывает PackagesToDelete.Add(HLODResourcesPackage)
691         Вызывает ActorHandlesToDelete.Add(HLODActorPair.Value)
693       Иначе
695         Объявляет — FWorldPartitionReference HLODActorRef = HLODActorPair.Value.ToReference();
696         Объявляет — AWorldPartitionHLOD* HLODActor = CastChecked<AWorldPartitionHLOD>(HLODActorRef.GetActor());
698         Вызывает ResetLoaders(HLODActor)
699         Вызывает WorldPartition->GetWorld()->EditorDestroyActor(HLODActor, /*bShouldModifyLevel=*/false)
700         Вызывает WorldPartition->OnPackageDeleted(HLODActor->GetPackage())
701         Вызывает HLODActor->UObject::Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
706   Если (PackagesToDelete.Num())
708     Вызывает PrivateUtils::DeletePackages(PackagesToDelete, Params.SourceControlHelper)
711   Если (ActorHandlesToDelete.Num())
713     Вызывает PrivateUtils::DeletePackages(WorldPartition, ActorHandlesToDelete, Params.SourceControlHelper)
717 Возвращает false
```

<a id="sym-1362755"></a>

## UWorldPartitionRuntimeHashSet::SetupHLODActors::__anonbfaf9e750202

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 285 · function

```
UWorldPartitionRuntimeHashSet::SetupHLODActors::__anonbfaf9e750202(const UActorDescContainerInstance* ActorDescContainerInstance)
```

Лямбда AST · строки 285–292

```
284 Захват лямбды — [&HLODCreationContext, &ContentBundleGuids, WorldPartition]
286 Вызывает ContentBundleGuids.Add(ActorDescContainerInstance->GetContentBundleGuid())
287 Цикл — for (UActorDescContainerInstance::TConstIterator<AWorldPartitionHLOD> HLODIterator(ActorDescContainerInstance); HLODIterator; ++HLODIterator)
289   Объявляет — FWorldPartitionHandle HLODActorHandle(WorldPartition, HLODIterator->GetGuid());
290   Вызывает HLODCreationContext.HLODActorDescs.Emplace(HLODIterator->GetActorName(), MoveTemp(HLODActorHandle))
```

<a id="sym-1362756"></a>

## UWorldPartitionRuntimeHashSet::SetupHLODActors::__anonbfaf9e750302

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 387 · function

```
UWorldPartitionRuntimeHashSet::SetupHLODActors::__anonbfaf9e750302(UDataLayerInstance* DataLayer)
```

Лямбда AST · строки 387–394

```
386 Захват лямбды — [StandaloneHLODWorld, &bDataLayersChanged]
388 Если (DataLayer->IsA<UDataLayerInstanceWithAsset>() && StandaloneHLODWorld->GetWorldDataLayers()->GetDataLayerInstance(DataLayer->GetAsset()) == nullptr)
390   Вызывает StandaloneHLODWorld->GetWorldDataLayers()->CreateDataLayer<UDataLayerInstanceWithAsset>(DataLayer->GetAsset())
391   Записывает в bDataLayersChanged значение true
393 Возвращает true
```

<a id="sym-1362757"></a>

## UWorldPartitionRuntimeHashSet::SetupHLODActors::__anonbfaf9e750402

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 405 · function

```
UWorldPartitionRuntimeHashSet::SetupHLODActors::__anonbfaf9e750402(const UActorDescContainerInstance* ActorDescContainerInstance)
```

Лямбда AST · строки 405–414

```
404 Захват лямбды — [&HLODCreationContext, &ContentBundleGuids, StandaloneHLODWorldPartition]
406 Если (ContentBundleGuids.Contains(ActorDescContainerInstance->GetContentBundleGuid()))
408   Цикл — for (FActorDescContainerInstanceCollection::TIterator<AWorldPartitionHLOD> HLODIterator(StandaloneHLODWorldPartition); HLODIterator; ++HLODIterator)
410     Объявляет — FWorldPartitionHandle HLODActorHandle(StandaloneHLODWorldPartition, HLODIterator->GetGuid());
411     Вызывает HLODCreationContext.HLODActorDescs.Emplace(HLODIterator->GetActorName(), MoveTemp(HLODActorHandle))
```

<a id="sym-1362758"></a>

## UWorldPartitionRuntimeHashSet::SetupHLODActors::__anonbfaf9e750502

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 444 · function

```
UWorldPartitionRuntimeHashSet::SetupHLODActors::__anonbfaf9e750502(const FGuid& ActorGuid)
```

Лямбда AST · строки 444–446

```
443 Захват лямбды — [this, ActorSetInstance, &ActorInstances]
445 Вызывает ActorInstances.Emplace(ActorGuid, ActorSetInstance)
```

<a id="sym-1362759"></a>

## UWorldPartitionRuntimeHashSet::SetupHLODActors::__anonbfaf9e750602

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetHLODGeneration.cpp, строка 459 · function

```
FName UWorldPartitionRuntimeHashSet::SetupHLODActors::__anonbfaf9e750602(const UHLODLayer* InHLODLayer)
```

Лямбда AST · строки 459–472

```
458 Захват лямбды — [this, MainRuntimePartition]
460 Объявляет — const URuntimePartition* HLODRuntimePartition = ResolveRuntimePartitionForHLODLayer(MainRuntimePartition->Name, InHLODLayer);
461 Если (!HLODRuntimePartition)
463   Возвращает NAME_None
466 Если (HLODRuntimePartition->IsA<URuntimePartitionPersistent>())
468   Возвращает NAME_None
471 Возвращает FName(*FString::Printf(TEXT("%s:%s"), *MainRuntimePartition->Name.ToString(), *HLODRuntimePartition->Name.ToString()))
```

<a id="sym-1362760"></a>

## UWorldPartitionRuntimeHashSet::GenerateRuntimePartitionsStreamingDescs

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetStreamingGeneration.cpp, строка 19 · function

```
bool UWorldPartitionRuntimeHashSet::GenerateRuntimePartitionsStreamingDescs(const IStreamingGenerationContext * StreamingGenerationContext,TMap<URuntimePartition *,TArray<URuntimePartition::FCellDescInstance>> & OutRuntimeCellDescs) const
```

AST · строки 19–112

```
21 Объявляет — UWorldPartition* WorldPartition = GetOuterUWorldPartition();
22 Объявляет — UWorld* World = WorldPartition->GetWorld();
23 Объявляет — UWorld* OuterWorld = GetTypedOuter<UWorld>();
24 Объявляет — const bool bIsMainWorldPartition = (World == OuterWorld);
26 Если (RuntimePartitions.IsEmpty())
28   Возвращает false
34 Объявляет — TMap<FName, URuntimePartition*> NameToRuntimePartitionMap;
36 Объявляет — TMap<URuntimePartition*, TArray<const IStreamingGenerationContext::FActorSetInstance*>> RuntimePartitionsToActorSetMap;
37 Вызывает StreamingGenerationContext->ForEachActorSetInstance([this, &NameToRuntimePartitionMap, &RuntimePartitionsToActorSetMap](const IStreamingGenerationContext::FActorSetInstance& ActorSetInstance) { URuntimePartition* RuntimePartition = nullptr; URuntimePartition** RuntimePartitionPtr = NameToRuntimePartitionMap.Find(ActorSetInstance.RuntimeGrid); if (RuntimePartitionPtr) { RuntimePartition = *RuntimePartitionPtr; } else { RuntimePartition = const_cast<URuntimePartition*>(ResolveRuntimePartition(ActorSetInstance.RuntimeGrid));// @todo-ow: GenerateStreaming() requires a non-const URuntimePartition object NameToRuntimePartitionMap.Emplace(ActorSetInstance.RuntimeGrid, RuntimePartition); } if (RuntimePartition) { RuntimePartitionsToActorSetMap.FindOrAdd(RuntimePartition).Add(&ActorSetInstance); } })
61 Объявляет — TMap<URuntimePartition*, TArray<URuntimePartition::FCellDesc>> RuntimePartitionsStreamingDescs;
62 Перебор — for (auto& [RuntimePartition, ActorSetInstances] : RuntimePartitionsToActorSetMap)
65   Объявляет — URuntimePartition::FGenerateStreamingParams GenerateStreamingParams;
66   Записывает в GenerateStreamingParams.ActorSetInstances значение &ActorSetInstances
68   Объявляет — URuntimePartition::FGenerateStreamingResult GenerateStreamingResult;
70   Если (!RuntimePartition->GenerateStreaming(GenerateStreamingParams, GenerateStreamingResult))
72     Возвращает false
75   Вызывает RuntimePartitionsStreamingDescs.Add(RuntimePartition, GenerateStreamingResult.RuntimeCellDescs)
78 Объявляет — TSet<FName> CellDescsNames;
79 Перебор — for (auto& [RuntimePartition, RuntimeCellDescs] : RuntimePartitionsStreamingDescs)
81   Перебор — for (const URuntimePartition::FCellDesc& RuntimeCellDesc : RuntimeCellDescs)
83     Объявляет — TMap<FDataLayersID, URuntimePartition::FCellDescInstance> RuntimeCellDescsInstancesSet;
85     Объявляет — bool bCellNameExists;
86     Вызывает CellDescsNames.Add(RuntimeCellDesc.Name, &bCellNameExists)
87     Вызывает check(!bCellNameExists)
90     Перебор — for (const IStreamingGenerationContext::FActorSetInstance* ActorSetInstance : RuntimeCellDesc.ActorSetInstances)
92       Объявляет — const FDataLayersID DataLayersID(ActorSetInstance->DataLayers);
93       Объявляет — URuntimePartition::FCellDescInstance* CellDescInstance = RuntimeCellDescsInstancesSet.Find(DataLayersID);
95       Если (!CellDescInstance)
97         Записывает в CellDescInstance значение &RuntimeCellDescsInstancesSet.Emplace(DataLayersID, URuntimePartition::FCellDescInstance(RuntimeCellDesc, RuntimePartition, ActorSetInstance->DataLayers, ActorSetInstance->ContentBundleID))
98         Вызывает CellDescInstance->ActorSetInstances.Empty()
101       Вызывает CellDescInstance->ActorSetInstances.Add(ActorSetInstance)
104     Перебор — for (auto& [DataLayersID, CellDescInstance] : RuntimeCellDescsInstancesSet)
106       Вызывает OutRuntimeCellDescs.FindOrAdd(RuntimePartition).Add(CellDescInstance)
111 Возвращает true
```

<a id="sym-1362761"></a>

## UWorldPartitionRuntimeHashSet::GenerateRuntimePartitionsStreamingDescs::__anon56982f780102

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetStreamingGeneration.cpp, строка 38 · function

```
UWorldPartitionRuntimeHashSet::GenerateRuntimePartitionsStreamingDescs::__anon56982f780102(const IStreamingGenerationContext::FActorSetInstance& ActorSetInstance)
```

Лямбда AST · строки 38–56

```
37 Захват лямбды — [this, &NameToRuntimePartitionMap, &RuntimePartitionsToActorSetMap]
39 Объявляет — URuntimePartition* RuntimePartition = nullptr;
40 Объявляет — URuntimePartition** RuntimePartitionPtr = NameToRuntimePartitionMap.Find(ActorSetInstance.RuntimeGrid);
42 Если (RuntimePartitionPtr)
44   Записывает в RuntimePartition значение *RuntimePartitionPtr
46 Иначе
48   Записывает в RuntimePartition значение const_cast<URuntimePartition*>(ResolveRuntimePartition(ActorSetInstance.RuntimeGrid))
49   Вызывает NameToRuntimePartitionMap.Emplace(ActorSetInstance.RuntimeGrid, RuntimePartition)
52 Если (RuntimePartition)
54   Вызывает RuntimePartitionsToActorSetMap.FindOrAdd(RuntimePartition).Add(&ActorSetInstance)
```

<a id="sym-1362762"></a>

## UWorldPartitionRuntimeHashSet::GenerateStreaming

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetStreamingGeneration.cpp, строка 114 · function

```
bool UWorldPartitionRuntimeHashSet::GenerateStreaming(UWorldPartitionStreamingPolicy * StreamingPolicy,const IStreamingGenerationContext * StreamingGenerationContext,TArray<FString> * OutPackagesToGenerate)
```

AST с фрагментами · строки 114–356

```
116 Вызывает verify(Super::GenerateStreaming(StreamingPolicy, StreamingGenerationContext, OutPackagesToGenerate))
118 Объявляет — UWorldPartition* WorldPartition = GetOuterUWorldPartition();
119 Объявляет — UWorld* World = WorldPartition->GetWorld();
120 Объявляет — UWorld* OuterWorld = GetTypedOuter<UWorld>();
121 Объявляет — const bool bIsMainWorldPartition = (World == OuterWorld);
124 Объявляет — const FString ContainerPackageName = StreamingGenerationContext->GetActorSetContainerForContextBaseContainerInstance()->ContainerInstanceCollection->GetBaseContainerInstancePackageName().ToString();
125 Объявляет — FString ContainerShortName = FPackageName::GetShortName(ContainerPackageName);
126 Если (!ContainerPackageName.StartsWith(TEXT("/Game/")))
128   Объявляет — TArray<FString> SplitContainerPath;
129   Если (ContainerPackageName.ParseIntoArray(SplitContainerPath, TEXT("/")))
131     Обновляет ContainerShortName операцией += с TEXT(".")
132     Обновляет ContainerShortName операцией += с SplitContainerPath[0]
139 Объявляет — TMap<URuntimePartition*, TArray<URuntimePartition::FCellDescInstance>> RuntimePartitionsStreamingDescs;
140 Вызывает GenerateRuntimePartitionsStreamingDescs(StreamingGenerationContext, RuntimePartitionsStreamingDescs)
147 Объявляет — auto CreateRuntimeCellFromCellDesc = [this](const URuntimePartition::FCellDescInstance& CellDescInstance, TSubclassOf<UWorldPartitionRuntimeCell> CellClass, TSubclassOf<UWorldPartitionRuntimeCellDataHashSet> CellDataClass) { const FCellUniqueId CellUniqueId = GetCellUniqueId(CellDescInstance); UWorldPartitionRuntimeCell* RuntimeCell = CreateRuntimeCell(CellClass, CellDataClass, CellUniqueId.Name, CellUniqueId.InstanceSuffix); RuntimeCell->SetDataLayers(CellDescInstance.DataLayerInstances); RuntimeCell->SetContentBundleUID(CellDescInstance.ContentBundleID); RuntimeCell->SetClientOnlyVisible(CellDescInstance.bClientOnlyVisible); const bool bIsHLOD = CellDescInstance.SourcePartition->HLODIndex != INDEX_NONE; const bool bBlockOnSlowStreaming = ResolveBlockOnSlowStreamingForCell(CellDescInstance.bBlockOnSlowStreaming, bIsHLOD, CellDescInstance.DataLayerInstances); RuntimeCell->SetBlockOnSlowLoading(bBlockOnSlowStreaming); RuntimeCell->SetIsHLOD(bIsHLOD); RuntimeCell->SetGuid(CellUniqueId.Guid); RuntimeCell->SetCellDebugColor(CellDescInstance.SourcePartition->DebugColor); UWorldPartitionRuntimeCellDataHashSet* RuntimeCellData = CastChecked<UWorldPartitionRuntimeCellDataHashSet>(RuntimeCell->RuntimeCellData); RuntimeCellData->DebugName = CellUniqueId.Name; RuntimeCellData->CellBounds = CellDescInstance.CellBounds; RuntimeCellData->HierarchicalLevel = CellDescInstance.bIsSpatiallyLoaded ? CellDescInstance.Level : MAX_int32; const int32 DataLayersStreamingPriority = GetDataLayersStreamingPriority(CellDescInstance.DataLayerInstances); RuntimeCellData->Priority = CellDescInstance.Priority + DataLayersStreamingPriority; RuntimeCellData->GridName = CellDescInstance.SourcePartition->Name; RuntimeCellData->bIs2D = CellDescInstance.bIs2D; return RuntimeCell; };
175 Вызывает CustomHLODActorToSourceCellsMap.Empty()
176 Вызывает StandaloneHLODActorToSourceCellsMap.Empty()
178 Объявляет — TMap<FGuid, FGuid> StandaloneHLODActorToCell;
179 Объявляет — TArray<UWorldPartitionRuntimeCell*> RuntimeCells;
180 Объявляет — TMap<URuntimePartition*, FRuntimePartitionStreamingData> RuntimePartitionsStreamingData;
181 Перебор — for (auto& [RuntimePartition, CellDescInstances] : RuntimePartitionsStreamingDescs)
183   Перебор — for (URuntimePartition::FCellDescInstance& CellDescInstance : CellDescInstances)
185     Объявляет — const bool bIsCellAlwaysLoaded = !CellDescInstance.bIsSpatiallyLoaded && !CellDescInstance.DataLayerInstances.Num() && !CellDescInstance.ContentBundleID.IsValid();
187     Объявляет — TArray<IStreamingGenerationContext::FActorInstance> CellActorInstances;
188     Если (PopulateCellActorInstances(CellDescInstance.ActorSetInstances, bIsMainWorldPartition, bIsCellAlwaysLoaded, CellActorInstances))
190       Объявляет — UWorldPartitionRuntimeCell* RuntimeCell = RuntimeCells.Emplace_GetRef(CreateRuntimeCellFromCellDesc(CellDescInstance, StreamingPolicy->GetRuntimeCellClass(), UWorldPartitionRuntimeCellDataHashSet::StaticClass()));
191       Вызывает RuntimeCell->SetIsAlwaysLoaded(bIsCellAlwaysLoaded)
192       Вызывает RuntimeCell->SetIsSpatiallyLoaded(CellDescInstance.bIsSpatiallyLoaded)
197       Объявляет — bool bRemovedAnyHLODPlaceholderActors = false;
198       Цикл — for (TArray<IStreamingGenerationContext::FActorInstance>::TIterator ActorInstanceIterator = CellActorInstances.CreateIterator(); ActorInstanceIterator; ++ActorInstanceIterator)
200         Если (ActorInstanceIterator->GetActorDescView().GetActorNativeClass()->IsChildOf<AWorldPartitionHLODSourceCellPlaceholder>())
202           Объявляет — const FHLODSourceCellPlaceholderActorDesc* PlaceholderDesc = static_cast<const FHLODSourceCellPlaceholderActorDesc*>(ActorInstanceIterator->GetActorDescView().GetActorDesc());
203           Объявляет — const EHLODSourceCellPlaceholderType PlaceholderType = PlaceholderDesc->GetPlaceholderType();
204           Вызывает check(PlaceholderType != EHLODSourceCellPlaceholderType::None)
206           Если (PlaceholderType == EHLODSourceCellPlaceholderType::StandaloneHLOD)
208             Вызывает StandaloneHLODActorToSourceCellsMap.Add(PlaceholderDesc->GetHLODActorGuid(), RuntimeCell->GetGuid())
210           Иначе
210             Если (PlaceholderType == EHLODSourceCellPlaceholderType::CustomHLOD)
212               Вызывает CustomHLODActorToSourceCellsMap.Add(PlaceholderDesc->GetHLODActorGuid(), RuntimeCell->GetGuid())
215           Вызывает ActorInstanceIterator.RemoveCurrent()
216           Записывает в bRemovedAnyHLODPlaceholderActors значение true
220       Вызывает RuntimeCell->SetIsCustomHLODPlaceholderCell(bRemovedAnyHLODPlaceholderActors && CellActorInstances.IsEmpty())
222       Если (WorldPartition->ShouldStripRuntimeCellByTransformerStack(RuntimeCell))
224         Вызывает RuntimeCells.Pop(EAllowShrinking::No)
225         Переходит к следующей итерации — continue;
228       Вызывает PopulateRuntimeCell(RuntimeCell, CellActorInstances, OutPackagesToGenerate)
230       Вызывает WorldPartition->ApplyRuntimeCellsTransformerStack(RuntimeCell)
233       Перебор — for (const IStreamingGenerationContext::FActorInstance& ActorInstance : CellActorInstances)
235         Объявляет — const FStreamingGenerationActorDescView& ActorDescView = ActorInstance.GetActorDescView();
236         Если (ActorDescView.GetActorNativeClass()->IsChildOf<AWorldPartitionHLOD>())
238           Объявляет — FGuid ActorInstanceGuid = ActorDescView.GetContainerInstance()->GetContainerID().GetActorGuid(ActorDescView.GetGuid());
239           Вызывает StandaloneHLODActorToCell.Add(ActorInstanceGuid, RuntimeCell->GetGuid())
243       Объявляет — UWorldPartitionRuntimeCellDataHashSet* RuntimeCellData = CastChecked<UWorldPartitionRuntimeCellDataHashSet>(RuntimeCell->RuntimeCellData);
245       Если (CellDescInstance.CellBounds.IsSet())
247         Если (!RuntimeCell->RuntimeCellData->HierarchicalLevel)
249           Выбор ветви — switch (CellDescInstance.SourcePartition->BoundsMethod)
251             Ветка ERuntimePartitionCellBoundsMethod::UseCellBounds
252               Записывает в RuntimeCell->RuntimeCellData->ContentBounds значение CellDescInstance.CellBounds.GetValue()
253               Выходит из ближайшего цикла или switch — break;
254             Ветка ERuntimePartitionCellBoundsMethod::UseMinContentCellBounds
255               Если (RuntimeCell->RuntimeCellData->ContentBounds.IsValid)
257                 Записывает в RuntimeCell->RuntimeCellData->ContentBounds значение RuntimeCell->RuntimeCellData->ContentBounds.Overlap(CellDescInstance.CellBounds.GetValue())
258                 Вызывает check(CellDescInstance.CellBounds.GetValue().IsValid)
260               Выходит из ближайшего цикла или switch — break;
266       Объявляет — FRuntimePartitionStreamingData& StreamingData = RuntimePartitionsStreamingData.FindOrAdd(CellDescInstance.SourcePartition);
268       Записывает в StreamingData.Name значение CellDescInstance.SourcePartition->Name
269       Записывает в StreamingData.LoadingRange значение CellDescInstance.SourcePartition->LoadingRange
271       Записывает в StreamingData.DebugName значение ContainerShortName + TEXT(".") + CellDescInstance.SourcePartition->Name.ToString()
273       Если (CellDescInstance.DataLayerInstances.Num())
275         Объявляет — const FDataLayersID DataLayerdID(CellDescInstance.DataLayerInstances);
276         Обновляет StreamingData.DebugName операцией += с FString::Printf(TEXT("_d%x"), DataLayerdID.GetHash())
279       Если (CellDescInstance.ContentBundleID.IsValid())
281         Обновляет StreamingData.DebugName операцией += с FString::Printf(TEXT("_c%s"), *UContentBundleDescriptor::GetContentBundleCompactString(CellDescInstance.ContentBundleID))
284       Если (CellDescInstance.bIsSpatiallyLoaded)
286         Вызывает StreamingData.SpatiallyLoadedCells.Add(RuntimeCell)
288       Иначе
290         Вызывает StreamingData.NonSpatiallyLoadedCells.Add(RuntimeCell)
298 Вызывает StreamingGenerationContext->ForEachActorSetContainerInstance([this, &StandaloneHLODActorToCell, World](const IStreamingGenerationContext::FActorSetContainerInstance& ActorSetContainerInstance) { const FStreamingGenerationActorDescViewMap* ActorDescViewMap = ActorSetContainerInstance.ActorDescViewMap; ActorDescViewMap->ForEachActorDescView([this, &StandaloneHLODActorToCell, World](const FStreamingGenerationActorDescView& ActorDescView) { if (ActorDescView.GetActorNativeClass()->IsChildOf<AWorldPartitionHLOD>()) { const FHLODActorDesc* ActorDesc = static_cast<const FHLODActorDesc*>(ActorDescView.GetActorDesc()); for (const FGuid& ExternalChildHLODActorGuid : ActorDesc->GetExternalChildHLODActors()) { // Find External Child HLOD Actor Instance Guid, as there can be multiple instances of the same level used as SubWP FGuid ExternalChildHLODActorInstanceGuid = ExternalChildHLODActorGuid; if (World) { if (UWorldPartitionStandaloneHLODSubsystem* StandaloneHLODSubsystem = UWorld::GetSubsystem<UWorldPartitionStandaloneHLODSubsystem>(World)) { FActorContainerID ExternalChildHLODActorContainerID; if (StandaloneHLODSubsystem->GetChildHLODActorsContainer(ActorDescView.GetContainerInstance()->GetContainerID(), ExternalChildHLODActorContainerID)) { ExternalChildHLODActorInstanceGuid = ExternalChildHLODActorContainerID.GetActorGuid(ExternalChildHLODActorGuid); } } } if (FGuid* CellGuidPtr = StandaloneHLODActorToCell.Find(ExternalChildHLODActorInstanceGuid)) { FGuid CellGuid = *CellGuidPtr; FGuid ActorInstanceGuid = ActorDescView.GetContainerInstance()->GetContainerID().GetActorGuid(ActorDescView.GetGuid()); if (FGuid* SourceCellGuidPtr = StandaloneHLODActorToSourceCellsMap.Find(ActorInstanceGuid)) { if (CellGuid != *SourceCellGuidPtr) { UE_LOGF(LogWorldPartition, Log, "External child HLOD actors of %ls are not in the same cell. Fix clustering settings!", *ActorDesc->GetActorNameString()) } } else { StandaloneHLODActorToSourceCellsMap.Add(ActorInstanceGuid, CellGuid); } } } } }); })
347 Вызывает check(RuntimeStreamingData.IsEmpty())
348 Перебор — for (auto& [Partition, StreamingData] : RuntimePartitionsStreamingData)
350   Вызывает StreamingData.CreatePartitionsSpatialIndex()
351   Вызывает RuntimeStreamingData.Emplace(MoveTemp(StreamingData))
354 Вызывает UpdateRuntimeDataGridMap()
355 Возвращает true
```

<a id="sym-1362763"></a>

## UWorldPartitionRuntimeHashSet::GenerateStreaming::__anon56982f780202

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetStreamingGeneration.cpp, строка 148 · function

```
UWorldPartitionRuntimeHashSet::GenerateStreaming::__anon56982f780202(const URuntimePartition::FCellDescInstance& CellDescInstance, TSubclassOf<UWorldPartitionRuntimeCell> CellClass, TSubclassOf<UWorldPartitionRuntimeCellDataHashSet> CellDataClass)
```

Лямбда AST · строки 148–173

```
147 Захват лямбды — [this]
149 Объявляет — const FCellUniqueId CellUniqueId = GetCellUniqueId(CellDescInstance);
151 Объявляет — UWorldPartitionRuntimeCell* RuntimeCell = CreateRuntimeCell(CellClass, CellDataClass, CellUniqueId.Name, CellUniqueId.InstanceSuffix);
153 Вызывает RuntimeCell->SetDataLayers(CellDescInstance.DataLayerInstances)
154 Вызывает RuntimeCell->SetContentBundleUID(CellDescInstance.ContentBundleID)
155 Вызывает RuntimeCell->SetClientOnlyVisible(CellDescInstance.bClientOnlyVisible)
156 Объявляет — const bool bIsHLOD = CellDescInstance.SourcePartition->HLODIndex != INDEX_NONE;
157 Объявляет — const bool bBlockOnSlowStreaming = ResolveBlockOnSlowStreamingForCell(CellDescInstance.bBlockOnSlowStreaming, bIsHLOD, CellDescInstance.DataLayerInstances);
158 Вызывает RuntimeCell->SetBlockOnSlowLoading(bBlockOnSlowStreaming)
159 Вызывает RuntimeCell->SetIsHLOD(bIsHLOD)
160 Вызывает RuntimeCell->SetGuid(CellUniqueId.Guid)
161 Вызывает RuntimeCell->SetCellDebugColor(CellDescInstance.SourcePartition->DebugColor)
163 Объявляет — UWorldPartitionRuntimeCellDataHashSet* RuntimeCellData = CastChecked<UWorldPartitionRuntimeCellDataHashSet>(RuntimeCell->RuntimeCellData);
164 Записывает в RuntimeCellData->DebugName значение CellUniqueId.Name
165 Записывает в RuntimeCellData->CellBounds значение CellDescInstance.CellBounds
166 Записывает в RuntimeCellData->HierarchicalLevel значение CellDescInstance.bIsSpatiallyLoaded ? CellDescInstance.Level : MAX_int32
167 Объявляет — const int32 DataLayersStreamingPriority = GetDataLayersStreamingPriority(CellDescInstance.DataLayerInstances);
168 Записывает в RuntimeCellData->Priority значение CellDescInstance.Priority + DataLayersStreamingPriority
169 Записывает в RuntimeCellData->GridName значение CellDescInstance.SourcePartition->Name
170 Записывает в RuntimeCellData->bIs2D значение CellDescInstance.bIs2D
172 Возвращает RuntimeCell
```

<a id="sym-1362764"></a>

## UWorldPartitionRuntimeHashSet::GenerateStreaming::__anon56982f780302

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetStreamingGeneration.cpp, строка 299 · function

```
UWorldPartitionRuntimeHashSet::GenerateStreaming::__anon56982f780302(const IStreamingGenerationContext::FActorSetContainerInstance& ActorSetContainerInstance)
```

Лямбда AST с фрагментами · строки 299–342

```
298 Захват лямбды — [this, &StandaloneHLODActorToCell, World]
300 Объявляет — const FStreamingGenerationActorDescViewMap* ActorDescViewMap = ActorSetContainerInstance.ActorDescViewMap;
301 Вызывает ActorDescViewMap->ForEachActorDescView([this, &StandaloneHLODActorToCell, World](const FStreamingGenerationActorDescView& ActorDescView) { if (ActorDescView.GetActorNativeClass()->IsChildOf<AWorldPartitionHLOD>()) { const FHLODActorDesc* ActorDesc = static_cast<const FHLODActorDesc*>(ActorDescView.GetActorDesc()); for (const FGuid& ExternalChildHLODActorGuid : ActorDesc->GetExternalChildHLODActors()) { // Find External Child HLOD Actor Instance Guid, as there can be multiple instances of the same level used as SubWP FGuid ExternalChildHLODActorInstanceGuid = ExternalChildHLODActorGuid; if (World) { if (UWorldPartitionStandaloneHLODSubsystem* StandaloneHLODSubsystem = UWorld::GetSubsystem<UWorldPartitionStandaloneHLODSubsystem>(World)) { FActorContainerID ExternalChildHLODActorContainerID; if (StandaloneHLODSubsystem->GetChildHLODActorsContainer(ActorDescView.GetContainerInstance()->GetContainerID(), ExternalChildHLODActorContainerID)) { ExternalChildHLODActorInstanceGuid = ExternalChildHLODActorContainerID.GetActorGuid(ExternalChildHLODActorGuid); } } } if (FGuid* CellGuidPtr = StandaloneHLODActorToCell.Find(ExternalChildHLODActorInstanceGuid)) { FGuid CellGuid = *CellGuidPtr; FGuid ActorInstanceGuid = ActorDescView.GetContainerInstance()->GetContainerID().GetActorGuid(ActorDescView.GetGuid()); if (FGuid* SourceCellGuidPtr = StandaloneHLODActorToSourceCellsMap.Find(ActorInstanceGuid)) { if (CellGuid != *SourceCellGuidPtr) { UE_LOGF(LogWorldPartition, Log, "External child HLOD actors of %ls are not in the same cell. Fix clustering settings!", *ActorDesc->GetActorNameString()) } } else { StandaloneHLODActorToSourceCellsMap.Add(ActorInstanceGuid, CellGuid); } } } } })
```

<a id="sym-1362765"></a>

## UWorldPartitionRuntimeHashSet::GenerateStreaming::__anon56982f780302::__anon56982f780402

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetStreamingGeneration.cpp, строка 302 · function

```
UWorldPartitionRuntimeHashSet::GenerateStreaming::__anon56982f780302::__anon56982f780402(const FStreamingGenerationActorDescView& ActorDescView)
```

Лямбда AST с фрагментами · строки 302–341

```
301 Захват лямбды — [this, &StandaloneHLODActorToCell, World]
303 Если (ActorDescView.GetActorNativeClass()->IsChildOf<AWorldPartitionHLOD>())
305   Объявляет — const FHLODActorDesc* ActorDesc = static_cast<const FHLODActorDesc*>(ActorDescView.GetActorDesc());
306   Перебор — for (const FGuid& ExternalChildHLODActorGuid : ActorDesc->GetExternalChildHLODActors())
309     Объявляет — FGuid ExternalChildHLODActorInstanceGuid = ExternalChildHLODActorGuid;
310     Если (World)
312       Если (UWorldPartitionStandaloneHLODSubsystem* StandaloneHLODSubsystem = UWorld::GetSubsystem<UWorldPartitionStandaloneHLODSubsystem>(World))
314         Объявляет — FActorContainerID ExternalChildHLODActorContainerID;
315         Если (StandaloneHLODSubsystem->GetChildHLODActorsContainer(ActorDescView.GetContainerInstance()->GetContainerID(), ExternalChildHLODActorContainerID))
317           Записывает в ExternalChildHLODActorInstanceGuid значение ExternalChildHLODActorContainerID.GetActorGuid(ExternalChildHLODActorGuid)
322     Если (FGuid* CellGuidPtr = StandaloneHLODActorToCell.Find(ExternalChildHLODActorInstanceGuid))
324       Объявляет — FGuid CellGuid = *CellGuidPtr;
325       Объявляет — FGuid ActorInstanceGuid = ActorDescView.GetContainerInstance()->GetContainerID().GetActorGuid(ActorDescView.GetGuid());
327       Если (FGuid* SourceCellGuidPtr = StandaloneHLODActorToSourceCellsMap.Find(ActorInstanceGuid))
329         Если (CellGuid != *SourceCellGuidPtr)
331           Вызывает UE_LOGF(LogWorldPartition, Log, "External child HLOD actors of %ls are not in the same cell. Fix clustering settings!", *ActorDesc->GetActorNameString())
334       Иначе
336         Вызывает StandaloneHLODActorToSourceCellsMap.Add(ActorInstanceGuid, CellGuid)
```

<a id="sym-1362766"></a>

## UWorldPartitionRuntimeHashSet::DumpStateLog

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetStreamingGeneration.cpp, строка 358 · function

```
void UWorldPartitionRuntimeHashSet::DumpStateLog(FHierarchicalLogArchive & Ar) const
```

AST · строки 358–393

```
360 Вызывает Super::DumpStateLog(Ar)
362 Вызывает Ar.Printf(TEXT("----------------------------------------------------------------------------------------------------------------"))
363 Вызывает Ar.Printf(TEXT("%s - Runtime Hash Set"), *GetWorld()->GetName())
364 Вызывает Ar.Printf(TEXT("----------------------------------------------------------------------------------------------------------------"))
366 Объявляет — TArray<const UWorldPartitionRuntimeCell*> StreamingCells;
367 Вызывает ForEachStreamingCells([&StreamingCells](const UWorldPartitionRuntimeCell* StreamingCell) { if (!StreamingCell->IsAlwaysLoaded() || !IsRunningCookCommandlet()) { StreamingCells.Add(StreamingCell); } return true; })
376 Вызывает StreamingCells.Sort([this](const UWorldPartitionRuntimeCell& A, const UWorldPartitionRuntimeCell& B) { if (A.IsAlwaysLoaded() == B.IsAlwaysLoaded()) { return A.GetFName().LexicalLess(B.GetFName()); } return A.IsAlwaysLoaded() > B.IsAlwaysLoaded(); })
386 Перебор — for (const UWorldPartitionRuntimeCell* StreamingCell : StreamingCells)
388   Объявляет — FHierarchicalLogArchive::FIndentScope CellIndentScope = Ar.PrintfIndent(TEXT("Content of Cell %s (%s)"), *StreamingCell->GetDebugName(), *StreamingCell->GetName());
389   Вызывает StreamingCell->DumpStateLog(Ar)
392 Вызывает Ar.Printf(TEXT(""))
```

<a id="sym-1362767"></a>

## UWorldPartitionRuntimeHashSet::DumpStateLog::__anon56982f780502

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetStreamingGeneration.cpp, строка 368 · function

```
UWorldPartitionRuntimeHashSet::DumpStateLog::__anon56982f780502(const UWorldPartitionRuntimeCell* StreamingCell)
```

Лямбда AST · строки 368–374

```
367 Захват лямбды — [&StreamingCells]
369 Если (!StreamingCell->IsAlwaysLoaded() || !IsRunningCookCommandlet())
371   Вызывает StreamingCells.Add(StreamingCell)
373 Возвращает true
```

<a id="sym-1362768"></a>

## UWorldPartitionRuntimeHashSet::DumpStateLog::__anon56982f780602

Source/Runtime/Engine/Private/WorldPartition/RuntimeHashSet/WorldPartitionRuntimeHashSetStreamingGeneration.cpp, строка 377 · function

```
UWorldPartitionRuntimeHashSet::DumpStateLog::__anon56982f780602(const UWorldPartitionRuntimeCell& A, const UWorldPartitionRuntimeCell& B)
```

Лямбда AST · строки 377–384

```
376 Захват лямбды — [this]
378 Если (A.IsAlwaysLoaded() == B.IsAlwaysLoaded())
380   Возвращает A.GetFName().LexicalLess(B.GetFName())
383 Возвращает A.IsAlwaysLoaded() > B.IsAlwaysLoaded()
```

<a id="sym-1362769"></a>

## FSquare2DGridHelper::FSquare2DGridHelper

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.cpp, строка 38 · function

```
FSquare2DGridHelper::FSquare2DGridHelper(const FBox & InWorldBounds,const FVector & InOrigin,int64 InCellSize,bool bUseAlignedGridLevels)
```

AST · строки 38–95

```
39 Инициализирует — : WorldBounds(InWorldBounds) , Origin(InOrigin) , CellSize(InCellSize)
44 Объявляет — int64 GridSize = 1;
45 Объявляет — int32 GridLevelCount = 1;
47 Если (WorldBounds.IsValid && CellSize)
49   Объявляет — const FVector2D DistMin = FVector2D(WorldBounds.Min - Origin).GetAbs();
50   Объявляет — const FVector2D DistMax = FVector2D(WorldBounds.Max - Origin).GetAbs();
51   Объявляет — const double WorldBoundsMaxExtent = FMath::Max(DistMin.GetMax(), DistMax.GetMax());
53   Если (WorldBoundsMaxExtent > 0)
55     Записывает в GridSize значение 2 * FMath::CeilToDouble(WorldBoundsMaxExtent / CellSize)
56     Если (!FMath::IsPowerOfTwo(GridSize))
58       Записывает в GridSize значение FMath::Pow(2, FMath::CeilToDouble(FMath::Log2(static_cast<double>(GridSize))))
60     Записывает в GridSize значение FMath::Max(GridSize, 1)
61     Записывает в GridLevelCount значение FMath::FloorLog2_64(GridSize) + 1
65 Если (!GridSize || !FMath::IsPowerOfTwo(GridSize))
67   Записывает в GridSize значение 1
68   Записывает в GridLevelCount значение 1
71 Вызывает Levels.Reserve(GridLevelCount)
72 Объявляет — int64 CurrentCellSize = CellSize;
73 Объявляет — int64 CurrentGridSize = GridSize;
74 Цикл — for (int32 Level = 0; Level < GridLevelCount; ++Level)
76   Объявляет — int64 LevelGridSize = CurrentGridSize;
78   Если (!bUseAlignedGridLevels)
84     Записывает в LevelGridSize значение (Level == GridLevelCount - 1) ? CurrentGridSize : CurrentGridSize + 1
87   Вызывает Levels.Emplace(FVector2D(InOrigin), CurrentCellSize, LevelGridSize, Level)
89   Обновляет CurrentCellSize операцией <<= с 1
90   Обновляет CurrentGridSize операцией >>= с 1
94 Вызывает GetAlwaysLoadedCell()
```

<a id="sym-1362770"></a>

## FSquare2DGridHelper::ForEachCells

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.cpp, строка 97 · function

```
void FSquare2DGridHelper::ForEachCells(TFunctionRef<void (const FSquare2DGridHelper::FGridLevel::FGridCell &)> InOperation) const
```

AST · строки 97–106

```
99 Цикл — for (int32 Level = 0; Level < Levels.Num(); Level++)
101   Перебор — for (const FSquare2DGridHelper::FGridLevel::FGridCell& ThisCell : Levels[Level].Cells)
103     Вызывает InOperation(ThisCell)
```

<a id="sym-1362771"></a>

## FSquare2DGridHelper::ForEachIntersectingCells

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.cpp, строка 108 · function

```
int32 FSquare2DGridHelper::ForEachIntersectingCells(const FBox & InBox,TFunctionRef<void (const FGridCellCoord &)> InOperation,int32 InStartLevel) const
```

AST · строки 108–118

```
110 Объявляет — int32 NumCells = 0;
112 Цикл — for (int32 Level = InStartLevel; Level < Levels.Num(); Level++)
114   Обновляет NumCells операцией += с Levels[Level].ForEachIntersectingCells(InBox, [InBox, Level, InOperation](const FGridCellCoord2& Coord) { InOperation(FGridCellCoord(Coord.X, Coord.Y, Level)); })
117 Возвращает NumCells
```

<a id="sym-1362772"></a>

## FSquare2DGridHelper::ForEachIntersectingCells::__anon08d3958a0102

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.cpp, строка 114 · function

```
FSquare2DGridHelper::ForEachIntersectingCells::__anon08d3958a0102(const FGridCellCoord2& Coord)
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — [InBox, Level, InOperation]
114 Вызывает InOperation(FGridCellCoord(Coord.X, Coord.Y, Level))
```

<a id="sym-1362773"></a>

## FSquare2DGridHelper::ForEachIntersectingCells

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.cpp, строка 120 · function

```
int32 FSquare2DGridHelper::ForEachIntersectingCells(const FSphere & InSphere,TFunctionRef<void (const FGridCellCoord &)> InOperation,int32 InStartLevel) const
```

AST · строки 120–130

```
122 Объявляет — int32 NumCells = 0;
124 Цикл — for (int32 Level = InStartLevel; Level < Levels.Num(); Level++)
126   Обновляет NumCells операцией += с Levels[Level].ForEachIntersectingCells(InSphere, [InSphere, Level, InOperation](const FGridCellCoord2& Coord) { InOperation(FGridCellCoord(Coord.X, Coord.Y, Level)); })
129 Возвращает NumCells
```

<a id="sym-1362774"></a>

## FSquare2DGridHelper::ForEachIntersectingCells::__anon08d3958a0202

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.cpp, строка 126 · function

```
FSquare2DGridHelper::ForEachIntersectingCells::__anon08d3958a0202(const FGridCellCoord2& Coord)
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [InSphere, Level, InOperation]
126 Вызывает InOperation(FGridCellCoord(Coord.X, Coord.Y, Level))
```

<a id="sym-1362775"></a>

## FSquare2DGridHelper::ForEachIntersectingCells

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.cpp, строка 132 · function

```
int32 FSquare2DGridHelper::ForEachIntersectingCells(const FSphericalSector & InShape,TFunctionRef<void (const FGridCellCoord &)> InOperation,int32 InStartLevel) const
```

AST · строки 132–142

```
134 Объявляет — int32 NumCells = 0;
136 Цикл — for (int32 Level = InStartLevel; Level < Levels.Num(); Level++)
138   Обновляет NumCells операцией += с Levels[Level].ForEachIntersectingCells(InShape, [Level, InOperation](const FGridCellCoord2& Coord) { InOperation(FGridCellCoord(Coord.X, Coord.Y, Level)); })
141 Возвращает NumCells
```

<a id="sym-1362776"></a>

## FSquare2DGridHelper::ForEachIntersectingCells::__anon08d3958a0302

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.cpp, строка 138 · function

```
FSquare2DGridHelper::ForEachIntersectingCells::__anon08d3958a0302(const FGridCellCoord2& Coord)
```

Лямбда AST · строки 138–138

```
138 Захват лямбды — [Level, InOperation]
138 Вызывает InOperation(FGridCellCoord(Coord.X, Coord.Y, Level))
```

<a id="sym-1362777"></a>

## GetGridHelper

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.cpp, строка 146 · function

```
FSquare2DGridHelper GetGridHelper(const FBox & WorldBounds,const FVector & GridOrigin,int64 GridCellSize,bool bUseAlignedGridLevels)
```

Возвращает результат FSquare2DGridHelper с аргументами WorldBounds, GridOrigin, GridCellSize, bUseAlignedGridLevels. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–150

```
149 Возвращает FSquare2DGridHelper(WorldBounds, GridOrigin, GridCellSize, bUseAlignedGridLevels)
```

<a id="sym-1362778"></a>

## GetPartitionedActors

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.cpp, строка 152 · function

```
FSquare2DGridHelper GetPartitionedActors(const FBox & WorldBounds,const FSpatialHashRuntimeGrid & Grid,const TArray<const IStreamingGenerationContext::FActorSetInstance * > & ActorSetInstances,const FSpatialHashSettings & Settings)
```

AST · строки 152–264

```
154 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GetPartitionedActors)
159 Объявляет — FSquare2DGridHelper PartitionedActors = GetGridHelper(WorldBounds, FVector(Grid.Origin, 0), Grid.CellSize, Settings.bUseAlignedGridLevels);
160 Объявляет — const bool bWorldBoundsValid = WorldBounds.IsValid && WorldBounds.GetExtent().Size2D() > 0;
161 Если (ensure(PartitionedActors.Levels.Num()) && bWorldBoundsValid)
163   Объявляет — int32 IntersectingCellCount = 0;
164   Объявляет — FSquare2DGridHelper::FGridLevel& LastGridLevel = PartitionedActors.Levels.Last();
165   Вызывает LastGridLevel.ForEachIntersectingCells(WorldBounds, [&IntersectingCellCount](const FGridCellCoord2& Coords) { ++IntersectingCellCount; })
166   Если (!ensure(IntersectingCellCount == 1))
168     Вызывает UE_LOGF(LogWorldPartition, Warning, "Can't find grid cell that encompasses world bounds.")
172 Объявляет — const int32 GridLevelCount = PartitionedActors.Levels.Num();
173 Объявляет — const int64 CellSize = PartitionedActors.GetLowestLevel().CellSize;
174 Объявляет — const float CellArea = CellSize * CellSize;
176 Объявляет — auto ShouldActorUseLocationPlacement = [CellArea, CellSize, GridLevelCount, &Settings](const IStreamingGenerationContext::FActorSetInstance* InActorSetInstance, const FBox2D& InActorSetInstanceBounds, int32& OutGridLevel) { OutGridLevel = 0; if (Settings.bPlaceSmallActorsUsingLocation && (InActorSetInstanceBounds.GetArea() <= CellArea)) { return true; } if (Settings.bPlacePartitionActorsUsingLocation) { bool bUseLocation = true; InActorSetInstance->ForEachActor([InActorSetInstance, &bUseLocation](const FGuid& ActorGuid) { const IWorldPartitionActorDescInstanceView& ActorDescView = InActorSetInstance->ActorSetContainerInstance->ActorDescViewMap->FindByGuidChecked(ActorGuid); if (!ActorDescView.GetActorNativeClass()->IsChildOf<APartitionActor>()) { bUseLocation = false; return false; } return true; }); if (bUseLocation) { // Find grid level that best matches actor set bounds const float MaxLength = InActorSetInstanceBounds.GetSize().GetMax(); OutGridLevel = FMath::Min(FMath::CeilToInt(FMath::Max<float>(FMath::Log2(MaxLength / CellSize), 0)), GridLevelCount - 1); } return bUseLocation; } return false; };
211 Перебор — for (const IStreamingGenerationContext::FActorSetInstance* ActorSetInstance : ActorSetInstances)
213   Вызывает check(ActorSetInstance->ActorSet->Actors.Num() > 0)
215   Объявляет — FSquare2DGridHelper::FGridLevel::FGridCell* GridCell = nullptr;
217   Если (ActorSetInstance->bIsSpatiallyLoaded)
219     Объявляет — const FBox2D ActorSetInstanceBounds(FVector2D(ActorSetInstance->Bounds.Min), FVector2D(ActorSetInstance->Bounds.Max));
220     Объявляет — int32 LocationPlacementGridLevel = 0;
221     Если (ShouldActorUseLocationPlacement(ActorSetInstance, ActorSetInstanceBounds, LocationPlacementGridLevel))
224       Объявляет — FGridCellCoord2 CellCoords;
225       Если (PartitionedActors.Levels[LocationPlacementGridLevel].GetCellCoords(ActorSetInstanceBounds.GetCenter(), CellCoords))
227         Записывает в GridCell значение &PartitionedActors.Levels[LocationPlacementGridLevel].GetCell(CellCoords)
230     Иначе
233       Объявляет — const FVector2D ClusterSize = ActorSetInstanceBounds.GetSize();
234       Объявляет — const double MinRequiredCellExtent = FMath::Max(ClusterSize.X, ClusterSize.Y);
235       Объявляет — const int32 FirstPotentialGridLevel = FMath::Max(FMath::CeilToDouble(FMath::Log2(MinRequiredCellExtent / (double)PartitionedActors.CellSize)), 0);
237       Цикл — for (int32 GridLevelIndex = FirstPotentialGridLevel; GridLevelIndex < PartitionedActors.Levels.Num(); GridLevelIndex++)
239         Объявляет — FSquare2DGridHelper::FGridLevel& GridLevel = PartitionedActors.Levels[GridLevelIndex];
241         Если (GridLevel.GetNumIntersectingCells(ActorSetInstance->Bounds) == 1)
243           Вызывает GridLevel.ForEachIntersectingCells(ActorSetInstance->Bounds, [&GridLevel, &GridCell](const FGridCellCoord2& Coords) { check(!GridCell); GridCell = &GridLevel.GetCell(Coords); })
249           Выходит из ближайшего цикла или switch — break;
255   Если (!GridCell)
257     Записывает в GridCell значение &PartitionedActors.GetAlwaysLoadedCell()
260   Вызывает GridCell->AddActorSetInstance(ActorSetInstance)
263 Возвращает PartitionedActors
```

<a id="sym-1362779"></a>

## GetPartitionedActors::__anon08d3958a0402

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.cpp, строка 165 · function

```
GetPartitionedActors::__anon08d3958a0402(const FGridCellCoord2& Coords)
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — [&IntersectingCellCount]
165 Операция — ++IntersectingCellCount
```

<a id="sym-1362780"></a>

## GetPartitionedActors::__anon08d3958a0502

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.cpp, строка 177 · function

```
GetPartitionedActors::__anon08d3958a0502(const IStreamingGenerationContext::FActorSetInstance* InActorSetInstance, const FBox2D& InActorSetInstanceBounds, int32& OutGridLevel)
```

Лямбда AST · строки 177–209

```
176 Захват лямбды — [CellArea, CellSize, GridLevelCount, &Settings]
178 Записывает в OutGridLevel значение 0
179 Если (Settings.bPlaceSmallActorsUsingLocation && (InActorSetInstanceBounds.GetArea() <= CellArea))
181   Возвращает true
184 Если (Settings.bPlacePartitionActorsUsingLocation)
186   Объявляет — bool bUseLocation = true;
187   Вызывает InActorSetInstance->ForEachActor([InActorSetInstance, &bUseLocation](const FGuid& ActorGuid) { const IWorldPartitionActorDescInstanceView& ActorDescView = InActorSetInstance->ActorSetContainerInstance->ActorDescViewMap->FindByGuidChecked(ActorGuid); if (!ActorDescView.GetActorNativeClass()->IsChildOf<APartitionActor>()) { bUseLocation = false; return false; } return true; })
199   Если (bUseLocation)
202     Объявляет — const float MaxLength = InActorSetInstanceBounds.GetSize().GetMax();
203     Записывает в OutGridLevel значение FMath::Min(FMath::CeilToInt(FMath::Max<float>(FMath::Log2(MaxLength / CellSize), 0)), GridLevelCount - 1)
205   Возвращает bUseLocation
208 Возвращает false
```

<a id="sym-1362781"></a>

## GetPartitionedActors::__anon08d3958a0502::__anon08d3958a0602

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.cpp, строка 188 · function

```
GetPartitionedActors::__anon08d3958a0502::__anon08d3958a0602(const FGuid& ActorGuid)
```

Лямбда AST · строки 188–198

```
187 Захват лямбды — [InActorSetInstance, &bUseLocation]
189 Объявляет — const IWorldPartitionActorDescInstanceView& ActorDescView = InActorSetInstance->ActorSetContainerInstance->ActorDescViewMap->FindByGuidChecked(ActorGuid);
191 Если (!ActorDescView.GetActorNativeClass()->IsChildOf<APartitionActor>())
193   Записывает в bUseLocation значение false
194   Возвращает false
197 Возвращает true
```

<a id="sym-1362782"></a>

## GetPartitionedActors::__anon08d3958a0702

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.cpp, строка 244 · function

```
GetPartitionedActors::__anon08d3958a0702(const FGridCellCoord2& Coords)
```

Лямбда AST · строки 244–247

```
243 Захват лямбды — [&GridLevel, &GridCell]
245 Вызывает check(!GridCell)
246 Записывает в GridCell значение &GridLevel.GetCell(Coords)
```

<a id="sym-1362783"></a>

## FSquare2DGridHelper::FGrid2D::DoesCircleSectorIntersectsCell

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.cpp, строка 268 · function

```
bool FSquare2DGridHelper::FGrid2D::DoesCircleSectorIntersectsCell(const FGridCellCoord2 & Coords,const FSphericalSector & InShape) const
```

Границы Ctags · строки 268–274

```
270 Объявляет — FBox2D CellBounds;
271 Вызывает GetCellBounds(Coords, CellBounds)
273 Возвращает InShape.IntersectsBox(CellBounds)
```

<a id="sym-1362784"></a>

## FSquare2DGridHelper::FGrid2D::ForEachIntersectingCells

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.cpp, строка 276 · function

```
int32 FSquare2DGridHelper::FGrid2D::ForEachIntersectingCells(const FSphericalSector & InShape,TFunctionRef<void (const FGridCellCoord2 &)> InOperation) const
```

Границы Ctags · строки 276–294

```
278 Вызывает check(!InShape.IsNearlyZero())
279 Объявляет — const bool bIsSphere = InShape.IsSphere();
281 Объявляет — int32 NumCells = 0;
282 Объявляет — const FSphere Sphere(InShape.GetCenter(), InShape.GetRadius());
283 Вызывает ForEachIntersectingCells(Sphere, [this, bIsSphere, InShape, InOperation, &NumCells](const FGridCellCoord2& Coords) { // If sector, filter coords that intersect sector if (bIsSphere || DoesCircleSectorIntersectsCell(Coords, InShape)) { InOperation(Coords); NumCells++; } })
293 Возвращает NumCells
```

<a id="sym-1362785"></a>

## FSquare2DGridHelper::FGrid2D::ForEachIntersectingCells::__anon08d3958a0802

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashGridHelper.cpp, строка 284 · function

```
FSquare2DGridHelper::FGrid2D::ForEachIntersectingCells::__anon08d3958a0802(const FGridCellCoord2& Coords)
```

Лямбда AST · строки 284–291

```
283 Захват лямбды — [this, bIsSphere, InShape, InOperation, &NumCells]
286 Если (bIsSphere || DoesCircleSectorIntersectsCell(Coords, InShape))
288   Вызывает InOperation(Coords)
289   Операция — NumCells++
```

<a id="sym-1362786"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWorldPartitionRuntimeSpatialHashHLOD,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1362787"></a>

## SavePackage

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 36 · function

```
void SavePackage(UPackage * Package,ISourceControlHelper * SourceControlHelper)
```

AST · строки 36–56

```
38 Если (SourceControlHelper)
40   Вызывает SourceControlHelper->Save(Package)
42 Иначе
44   Вызывает Package->MarkAsFullyLoaded()
46   Объявляет — FPackagePath PackagePath = FPackagePath::FromPackageNameChecked(Package->GetName());
47   Объявляет — const FString PackageFileName = PackagePath.GetLocalFullPath();
48   Объявляет — FSavePackageArgs SaveArgs;
49   Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
50   Если (!UPackage::SavePackage(Package, nullptr, *PackageFileName, SaveArgs))
52     Вызывает UE_LOGF(LogWorldPartitionRuntimeSpatialHashHLOD, Error, "Error saving package %ls.", *Package->GetName())
53     Вызывает check(0)
```

<a id="sym-1362788"></a>

## DeletePackage

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 58 · function

```
void DeletePackage(const FString & PackageName,ISourceControlHelper * SourceControlHelper)
```

AST · строки 58–71

```
60 Объявляет — FPackagePath PackagePath = FPackagePath::FromPackageNameChecked(PackageName);
61 Объявляет — const FString PackageFileName = PackagePath.GetLocalFullPath();
63 Если (SourceControlHelper)
65   Вызывает SourceControlHelper->Delete(PackageFileName)
67 Иначе
69   Вызывает FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*PackageFileName)
```

<a id="sym-1362789"></a>

## DeletePackage

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 73 · function

```
void DeletePackage(UPackage * Package,ISourceControlHelper * SourceControlHelper)
```

AST · строки 73–83

```
75 Если (SourceControlHelper)
77   Вызывает SourceControlHelper->Delete(Package)
79 Иначе
81   Вызывает DeletePackage(Package->GetName(), SourceControlHelper)
```

<a id="sym-1362790"></a>

## DeletePackage

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 85 · function

```
void DeletePackage(UWorldPartition * WorldPartition,FWorldPartitionActorDescInstance * ActorDescInstance,ISourceControlHelper * SourceControlHelper)
```

AST · строки 85–97

```
87 Если (ActorDescInstance->IsLoaded())
89   Вызывает DeletePackage(ActorDescInstance->GetActor()->GetPackage(), SourceControlHelper)
90   Вызывает WorldPartition->OnPackageDeleted(ActorDescInstance->GetActor()->GetPackage())
92 Иначе
94   Вызывает DeletePackage(ActorDescInstance->GetActorPackage().ToString(), SourceControlHelper)
95   Вызывает WorldPartition->RemoveActor(ActorDescInstance->GetGuid())
```

<a id="sym-1362791"></a>

## GameTick

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 99 · function

```
void GameTick(UWorld * InWorld)
```

AST · строки 99–115

```
101 Объявляет — static int32 TickRendering = 0;
102 Объявляет — static const int32 FlushRenderingFrequency = 256;
105 Если (FWorldPartitionHelpers::ShouldCollectGarbage())
107   Вызывает FWorldPartitionHelpers::DoCollectGarbage()
111 Если (((++TickRendering % FlushRenderingFrequency) == 0) && IsAllowCommandletRendering())
113   Вызывает FWorldPartitionHelpers::FakeEngineTick(InWorld)
```

<a id="sym-1362792"></a>

## GenerateHLODActorsForGrid

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 117 · function

```
TArray<FGuid> GenerateHLODActorsForGrid(UWorldPartition * WorldPartition,const IStreamingGenerationContext * StreamingGenerationContext,const UWorldPartition::FSetupHLODActorsParams & Params,const FSpatialHashRuntimeGrid & RuntimeGrid,uint32 HLODLevel,FHLODCreationContext & Context,ISourceControlHelper * SourceControlHelper,const TArray<const IStreamingGenerationContext::FActorSetInstance * > & ActorSetInstances,TArray<FName> & NewActors,TArray<FName> & DirtyActors,const FSpatialHashSettings & Settings)
```

AST с фрагментами · строки 117–289

```
119 Объявляет — IWorldPartitionHLODUtilitiesModule* WPHLODUtilitiesModule = FModuleManager::Get().LoadModulePtr<IWorldPartitionHLODUtilitiesModule>("WorldPartitionHLODUtilities");
120 Объявляет — IWorldPartitionHLODUtilities* WPHLODUtilities = WPHLODUtilitiesModule != nullptr ? WPHLODUtilitiesModule->GetUtilities() : nullptr;
121 Если (WPHLODUtilities == nullptr)
123   Вызывает UE_LOGF(LogWorldPartition, Error, "%s requires plugin 'World Partition HLOD Utilities'.", __FUNCTION__)
124   Возвращает {}
127 Объявляет — const FBox WorldBounds = StreamingGenerationContext->GetWorldBounds();
128 Объявляет — const FSquare2DGridHelper PartitionedActors = GetPartitionedActors(WorldBounds, RuntimeGrid, ActorSetInstances, Settings);
129 Объявляет — const FSquare2DGridHelper::FGridLevel::FGridCell& AlwaysLoadedCell = PartitionedActors.GetAlwaysLoadedCell();
131 Объявляет — auto ShouldGenerateHLODActors = [&AlwaysLoadedCell](const FSquare2DGridHelper::FGridLevel::FGridCell& GridCell, const FSquare2DGridHelper::FGridLevel::FGridCellDataChunk& GridCellDataChunk) { const bool bIsCellAlwaysLoaded = &GridCell == &AlwaysLoadedCell; const bool bChunkHasActors = !GridCellDataChunk.GetActorSetInstances().IsEmpty(); const bool bShouldGenerateHLODActors = !bIsCellAlwaysLoaded && bChunkHasActors; return bShouldGenerateHLODActors; };
140 Объявляет — UWorld* OuterWorld = WorldPartition->GetTypedOuter<UWorld>();
143 Объявляет — int32 NbCellsToProcess = 0;
144 Вызывает PartitionedActors.ForEachCells([&](const FSquare2DGridHelper::FGridLevel::FGridCell& GridCell) { for (const FSquare2DGridHelper::FGridLevel::FGridCellDataChunk& GridCellDataChunk : GridCell.GetDataChunks()) { const bool bShouldGenerateHLODActors = ShouldGenerateHLODActors(GridCell, GridCellDataChunk); if (bShouldGenerateHLODActors) { NbCellsToProcess++; } } })
156 Вызывает UE_LOGF(LogWorldPartitionRuntimeSpatialHashHLOD, Verbose, "%ls %ls...", *LOCTEXT("BuildingHLODsForGrid", "Building HLODs for grid").ToString(), *RuntimeGrid.GridName.ToString())
158 Объявляет — FScopedSlowTask SlowTask(NbCellsToProcess, FText::FromString(FString::Printf(TEXT("%s %s..."), *LOCTEXT("BuildingHLODsForGrid", "Building HLODs for grid").ToString(), *RuntimeGrid.GridName.ToString())));
159 Вызывает SlowTask.MakeDialog()
161 Объявляет — TArray<FGuid> GridHLODActors;
162 Вызывает PartitionedActors.ForEachCells([&](const FSquare2DGridHelper::FGridLevel::FGridCell& GridCell) { const FGridCellCoord CellCoord = GridCell.GetCoords(); FBox2D CellBounds2D; PartitionedActors.GetCellBounds(CellCoord, CellBounds2D); FGridCellCoord CellGlobalCoord; verify(PartitionedActors.GetCellGlobalCoords(CellCoord, CellGlobalCoord)); for (const FSquare2DGridHelper::FGridLevel::FGridCellDataChunk& GridCellDataChunk : GridCell.GetDataChunks()) { // Fake tick GameTick(WorldPartition->GetWorld()); const bool bShouldGenerateHLODActors = ShouldGenerateHLODActors(GridCell, GridCellDataChunk); if (bShouldGenerateHLODActors) { SlowTask.EnterProgressFrame(1); const FGuid CellGuid = UWorldPartitionRuntimeSpatialHash::GetCellGuid(RuntimeGrid.GridName, RuntimeGrid.CellSize, CellGlobalCoord, GridCellDataChunk.GetDataLayersID(), GridCellDataChunk.GetContentBundleID()); const FString CellName = UWorldPartitionRuntimeSpatialHash::GetCellNameString(OuterWorld, RuntimeGrid.GridName, CellGlobalCoord, GridCellDataChunk.GetDataLayersID(), GridCellDataChunk.GetContentBundleID()); UE_LOGF(LogWorldPartitionRuntimeSpatialHashHLOD, Verbose, "%ls %ls -> %ls...", *CellName, *LOCTEXT("CreatingHLODCell", "Creating HLOD for cell").ToString() , *CellCoord.ToString()); TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*CellCoord.ToString()); UE_LOGF(LogWorldPartitionRuntimeSpatialHashHLOD, Display, "[%d / %d] %ls %ls...", (int32)SlowTask.CompletedWork + 1, (int32)SlowTask.TotalAmountOfWork, *LOCTEXT("ProcessingCell", "Processing cell").ToString(), *CellName); // We know the cell's 2D bound but must figure out the bounds in Z FBox CellBounds = FBox(FVector(CellBounds2D.Min, MAX_dbl), FVector(CellBounds2D.Max, -MAX_dbl)); TArray<IStreamingGenerationContext::FActorInstance> ActorInstances; for (const IStreamingGenerationContext::FActorSetInstance* ActorSetInstance : GridCellDataChunk.GetActorSetInstances()) { ActorSetInstance->ForEachActor([&ActorInstances, ActorSetInstance, &CellBounds](const FGuid& ActorGuid) { const IStreamingGenerationContext::FActorInstance& ActorInstance = ActorInstances.Emplace_GetRef(ActorGuid, ActorSetInstance); const FBox RuntimeBounds = ActorInstance.GetActorDescView().GetRuntimeBounds(); if (RuntimeBounds.IsValid) { CellBounds.Min.Z = FMath::Min(CellBounds.Min.Z, RuntimeBounds.Min.Z); CellBounds.Max.Z = FMath::Max(CellBounds.Max.Z, RuntimeBounds.Max.Z); } }); } // Ensure the Z bounds are valid check(CellBounds.Min.Z <= CellBounds.Max.Z); FHLODCreationParams CreationParams; CreationParams.WorldPartition = WorldPartition; CreationParams.TargetWorld = WorldPartition->GetWorld(); CreationParams.CellGuid = CellGuid; CreationParams.CellName = CellName; CreationParams.GetRuntimeGrid = [HLODLevel](const UHLODLayer* HLODLayer) { PRAGMA_DISABLE_DEPRECATION_WARNINGS bool bIsSpatiallyLoaded = HLODLayer->IsSpatiallyLoaded(); int32 CellSize = HLODLayer->GetCellSize(); double LoadingRange = HLODLayer->GetLoadingRange(); PRAGMA_ENABLE_DEPRECATION_WARNINGS return !bIsSpatiallyLoaded ? NAME_None : FName(UWorldPartitionRuntimeSpatialHash::GetHLODGridName(HLODLevel, CellSize, LoadingRange)); }; CreationParams.HLODLevel = HLODLevel; CreationParams.MinVisibleDistance = RuntimeGrid.LoadingRange; CreationParams.ContentBundleGuid = GridCellDataChunk.GetContentBundleID(); CreationParams.DataLayerInstances = GridCellDataChunk.GetDataLayers(); CreationParams.bIsStandalone = false; CreationParams.Filters = Params.Filters; TArray<AWorldPartitionHLOD*> CellHLODActors = WPHLODUtilities->CreateHLODActors(Context, CreationParams, ActorInstances); if (!CellHLODActors.IsEmpty()) { TArray<AWorldPartitionHLOD*> NewCellHLODActors; for (AWorldPartitionHLOD* CellHLODActor : CellHLODActors) { FGuid ActorGuid = CellHLODActor->GetActorGuid(); GridHLODActors.Add(ActorGuid); UPackage* CellHLODActorPackage = CellHLODActor->GetPackage(); if (CellHLODActorPackage->HasAnyPackageFlags(PKG_NewlyCreated)) { NewCellHLODActors.Add(CellHLODActor); NewActors.Add(CellHLODActor->GetFName()); } else if (CellHLODActorPackage->IsDirty()) { DirtyActors.Add(CellHLODActor->GetFName()); } } if (!Params.bReportOnly) { for (AWorldPartitionHLOD* CellHLODActor : CellHLODActors) { if (CellHLODActor->GetPackage()->IsDirty()) { SavePackage(CellHLODActor->GetPackage(), SourceControlHelper); } } } // Update newly created HLOD actors for (AWorldPartitionHLOD* CellHLODActor : NewCellHLODActors) { Context.ActorReferences.Emplace(WorldPartition, CellHLODActor->GetActorGuid()); } } // Unload actors Context.ActorReferences.Empty(); } } })
282 Вызывает UPackage::WaitForAsyncFileWrites()
286 Вызывает FWorldPartitionHelpers::DoCollectGarbage()
288 Возвращает GridHLODActors
```

<a id="sym-1362793"></a>

## GenerateHLODActorsForGrid::__anon38cbdb8b0102

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 132 · function

```
GenerateHLODActorsForGrid::__anon38cbdb8b0102(const FSquare2DGridHelper::FGridLevel::FGridCell& GridCell, const FSquare2DGridHelper::FGridLevel::FGridCellDataChunk& GridCellDataChunk)
```

Лямбда AST · строки 132–138

```
131 Захват лямбды — [&AlwaysLoadedCell]
133 Объявляет — const bool bIsCellAlwaysLoaded = &GridCell == &AlwaysLoadedCell;
134 Объявляет — const bool bChunkHasActors = !GridCellDataChunk.GetActorSetInstances().IsEmpty();
136 Объявляет — const bool bShouldGenerateHLODActors = !bIsCellAlwaysLoaded && bChunkHasActors;
137 Возвращает bShouldGenerateHLODActors
```

<a id="sym-1362794"></a>

## GenerateHLODActorsForGrid::__anon38cbdb8b0202

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 145 · function

```
GenerateHLODActorsForGrid::__anon38cbdb8b0202(const FSquare2DGridHelper::FGridLevel::FGridCell& GridCell)
```

Лямбда AST · строки 145–154

```
144 Захват лямбды — [&]
146 Перебор — for (const FSquare2DGridHelper::FGridLevel::FGridCellDataChunk& GridCellDataChunk : GridCell.GetDataChunks())
148   Объявляет — const bool bShouldGenerateHLODActors = ShouldGenerateHLODActors(GridCell, GridCellDataChunk);
149   Если (bShouldGenerateHLODActors)
151     Операция — NbCellsToProcess++
```

<a id="sym-1362795"></a>

## GenerateHLODActorsForGrid::__anon38cbdb8b0302

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 163 · function

```
GenerateHLODActorsForGrid::__anon38cbdb8b0302(const FSquare2DGridHelper::FGridLevel::FGridCell& GridCell)
```

Лямбда AST с фрагментами · строки 163–279

```
162 Захват лямбды — [&]
164 Объявляет — const FGridCellCoord CellCoord = GridCell.GetCoords();
166 Объявляет — FBox2D CellBounds2D;
167 Вызывает PartitionedActors.GetCellBounds(CellCoord, CellBounds2D)
169 Объявляет — FGridCellCoord CellGlobalCoord;
170 Вызывает verify(PartitionedActors.GetCellGlobalCoords(CellCoord, CellGlobalCoord))
172 Перебор — for (const FSquare2DGridHelper::FGridLevel::FGridCellDataChunk& GridCellDataChunk : GridCell.GetDataChunks())
175   Вызывает GameTick(WorldPartition->GetWorld())
177   Объявляет — const bool bShouldGenerateHLODActors = ShouldGenerateHLODActors(GridCell, GridCellDataChunk);
178   Если (bShouldGenerateHLODActors)
180     Вызывает SlowTask.EnterProgressFrame(1)
182     Объявляет — const FGuid CellGuid = UWorldPartitionRuntimeSpatialHash::GetCellGuid(RuntimeGrid.GridName, RuntimeGrid.CellSize, CellGlobalCoord, GridCellDataChunk.GetDataLayersID(), GridCellDataChunk.GetContentBundleID());
183     Объявляет — const FString CellName = UWorldPartitionRuntimeSpatialHash::GetCellNameString(OuterWorld, RuntimeGrid.GridName, CellGlobalCoord, GridCellDataChunk.GetDataLayersID(), GridCellDataChunk.GetContentBundleID());
185     Вызывает UE_LOGF(LogWorldPartitionRuntimeSpatialHashHLOD, Verbose, "%ls %ls -> %ls...", *CellName, *LOCTEXT("CreatingHLODCell", "Creating HLOD for cell").ToString() , *CellCoord.ToString())
187     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*CellCoord.ToString())
189     Вызывает UE_LOGF(LogWorldPartitionRuntimeSpatialHashHLOD, Display, "[%d / %d] %ls %ls...", (int32)SlowTask.CompletedWork + 1, (int32)SlowTask.TotalAmountOfWork, *LOCTEXT("ProcessingCell", "Processing cell").ToString(), *CellName)
192     Объявляет — FBox CellBounds = FBox(FVector(CellBounds2D.Min, MAX_dbl), FVector(CellBounds2D.Max, -MAX_dbl));
194     Объявляет — TArray<IStreamingGenerationContext::FActorInstance> ActorInstances;
195     Перебор — for (const IStreamingGenerationContext::FActorSetInstance* ActorSetInstance : GridCellDataChunk.GetActorSetInstances())
197       Вызывает ActorSetInstance->ForEachActor([&ActorInstances, ActorSetInstance, &CellBounds](const FGuid& ActorGuid) { const IStreamingGenerationContext::FActorInstance& ActorInstance = ActorInstances.Emplace_GetRef(ActorGuid, ActorSetInstance); const FBox RuntimeBounds = ActorInstance.GetActorDescView().GetRuntimeBounds(); if (RuntimeBounds.IsValid) { CellBounds.Min.Z = FMath::Min(CellBounds.Min.Z, RuntimeBounds.Min.Z); CellBounds.Max.Z = FMath::Max(CellBounds.Max.Z, RuntimeBounds.Max.Z); } })
211     Вызывает check(CellBounds.Min.Z <= CellBounds.Max.Z)
213     Объявляет — FHLODCreationParams CreationParams;
214     Записывает в CreationParams.WorldPartition значение WorldPartition
215     Записывает в CreationParams.TargetWorld значение WorldPartition->GetWorld()
216     Записывает в CreationParams.CellGuid значение CellGuid
217     Записывает в CreationParams.CellName значение CellName
218     Записывает в CreationParams.GetRuntimeGrid значение [HLODLevel](const UHLODLayer* HLODLayer) { PRAGMA_DISABLE_DEPRECATION_WARNINGS bool bIsSpatiallyLoaded = HLODLayer->IsSpatiallyLoaded(); int32 CellSize = HLODLayer->GetCellSize(); double LoadingRange = HLODLayer->GetLoadingRange(); PRAGMA_ENABLE_DEPRECATION_WARNINGS return !bIsSpatiallyLoaded ? NAME_None : FName(UWorldPartitionRuntimeSpatialHash::GetHLODGridName(HLODLevel, CellSize, LoadingRange)); }
228     Записывает в CreationParams.HLODLevel значение HLODLevel
229     Записывает в CreationParams.MinVisibleDistance значение RuntimeGrid.LoadingRange
230     Записывает в CreationParams.ContentBundleGuid значение GridCellDataChunk.GetContentBundleID()
231     Записывает в CreationParams.DataLayerInstances значение GridCellDataChunk.GetDataLayers()
232     Записывает в CreationParams.bIsStandalone значение false
233     Записывает в CreationParams.Filters значение Params.Filters
235     Объявляет — TArray<AWorldPartitionHLOD*> CellHLODActors = WPHLODUtilities->CreateHLODActors(Context, CreationParams, ActorInstances);
236     Если (!CellHLODActors.IsEmpty())
238       Объявляет — TArray<AWorldPartitionHLOD*> NewCellHLODActors;
240       Перебор — for (AWorldPartitionHLOD* CellHLODActor : CellHLODActors)
242         Объявляет — FGuid ActorGuid = CellHLODActor->GetActorGuid();
243         Вызывает GridHLODActors.Add(ActorGuid)
245         Объявляет — UPackage* CellHLODActorPackage = CellHLODActor->GetPackage();
246         Если (CellHLODActorPackage->HasAnyPackageFlags(PKG_NewlyCreated))
248           Вызывает NewCellHLODActors.Add(CellHLODActor)
249           Вызывает NewActors.Add(CellHLODActor->GetFName())
251         Иначе
251           Если (CellHLODActorPackage->IsDirty())
253             Вызывает DirtyActors.Add(CellHLODActor->GetFName())
257       Если (!Params.bReportOnly)
259         Перебор — for (AWorldPartitionHLOD* CellHLODActor : CellHLODActors)
261           Если (CellHLODActor->GetPackage()->IsDirty())
263             Вызывает SavePackage(CellHLODActor->GetPackage(), SourceControlHelper)
269       Перебор — for (AWorldPartitionHLOD* CellHLODActor : NewCellHLODActors)
271         Вызывает Context.ActorReferences.Emplace(WorldPartition, CellHLODActor->GetActorGuid())
276     Вызывает Context.ActorReferences.Empty()
```

<a id="sym-1362796"></a>

## GenerateHLODActorsForGrid::__anon38cbdb8b0302::__anon38cbdb8b0402

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 198 · function

```
GenerateHLODActorsForGrid::__anon38cbdb8b0302::__anon38cbdb8b0402(const FGuid& ActorGuid)
```

Лямбда AST · строки 198–207

```
197 Захват лямбды — [&ActorInstances, ActorSetInstance, &CellBounds]
199 Объявляет — const IStreamingGenerationContext::FActorInstance& ActorInstance = ActorInstances.Emplace_GetRef(ActorGuid, ActorSetInstance);
200 Объявляет — const FBox RuntimeBounds = ActorInstance.GetActorDescView().GetRuntimeBounds();
202 Если (RuntimeBounds.IsValid)
204   Записывает в CellBounds.Min.Z значение FMath::Min(CellBounds.Min.Z, RuntimeBounds.Min.Z)
205   Записывает в CellBounds.Max.Z значение FMath::Max(CellBounds.Max.Z, RuntimeBounds.Max.Z)
```

<a id="sym-1362797"></a>

## GenerateHLODActorsForGrid::__anon38cbdb8b0302::__anon38cbdb8b0502

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 219 · function

```
GenerateHLODActorsForGrid::__anon38cbdb8b0302::__anon38cbdb8b0502(const UHLODLayer* HLODLayer)
```

Лямбда AST с фрагментами · строки 219–227

```
218 Захват лямбды — [HLODLevel]
220 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bool bIsSpatiallyLoaded = HLODLayer->IsSpatiallyLoaded();
222 Объявляет — int32 CellSize = HLODLayer->GetCellSize();
223 Объявляет — double LoadingRange = HLODLayer->GetLoadingRange();
224 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return
226 Операция — !bIsSpatiallyLoaded ? NAME_None : FName(UWorldPartitionRuntimeSpatialHash::GetHLODGridName(HLODLevel, CellSize, LoadingRange))
```

<a id="sym-1362798"></a>

## GatherHLODLayers

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 292 · function

```
TMap<UHLODLayer *,int32> GatherHLODLayers(const IStreamingGenerationContext * StreamingGenerationContext,const UWorldPartition * WorldPartition)
```

AST · строки 292–328

```
295 Объявляет — TMap<UHLODLayer*, int32> HLODLayersLevel;
297 Вызывает StreamingGenerationContext->ForEachActorSetContainerInstance([&HLODLayersLevel, WorldPartition](const IStreamingGenerationContext::FActorSetContainerInstance& ActorSetContainerInstance) { const FStreamingGenerationActorDescViewMap* ActorDescViewMap = ActorSetContainerInstance.ActorDescViewMap; ActorDescViewMap->ForEachActorDescView([&HLODLayersLevel, WorldPartition](const FStreamingGenerationActorDescView& ActorDescView) { if (!ActorDescView.GetActorNativeClass()->IsChildOf<AWorldPartitionHLOD>()) { if (ActorDescView.GetActorIsHLODRelevant()) { UHLODLayer* HLODLayer = Cast<UHLODLayer>(ActorDescView.GetHLODLayer().TryLoad()); // If layer was already encountered, no need to process it again if (!HLODLayersLevel.Contains(HLODLayer)) { // Walk up the parent HLOD layers, keep track of HLOD level int32 CurrentHLODLevel = 0; while (HLODLayer != nullptr) { int32& HLODLevel = HLODLayersLevel.FindOrAdd(HLODLayer); HLODLevel = FMath::Max(HLODLevel, CurrentHLODLevel); HLODLayer = HLODLayer->GetParentLayer(); CurrentHLODLevel++; } } } } }); })
327 Возвращает HLODLayersLevel
```

<a id="sym-1362799"></a>

## GatherHLODLayers::__anon38cbdb8b0602

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 298 · function

```
GatherHLODLayers::__anon38cbdb8b0602(const IStreamingGenerationContext::FActorSetContainerInstance& ActorSetContainerInstance)
```

Лямбда AST · строки 298–325

```
297 Захват лямбды — [&HLODLayersLevel, WorldPartition]
299 Объявляет — const FStreamingGenerationActorDescViewMap* ActorDescViewMap = ActorSetContainerInstance.ActorDescViewMap;
300 Вызывает ActorDescViewMap->ForEachActorDescView([&HLODLayersLevel, WorldPartition](const FStreamingGenerationActorDescView& ActorDescView) { if (!ActorDescView.GetActorNativeClass()->IsChildOf<AWorldPartitionHLOD>()) { if (ActorDescView.GetActorIsHLODRelevant()) { UHLODLayer* HLODLayer = Cast<UHLODLayer>(ActorDescView.GetHLODLayer().TryLoad()); // If layer was already encountered, no need to process it again if (!HLODLayersLevel.Contains(HLODLayer)) { // Walk up the parent HLOD layers, keep track of HLOD level int32 CurrentHLODLevel = 0; while (HLODLayer != nullptr) { int32& HLODLevel = HLODLayersLevel.FindOrAdd(HLODLayer); HLODLevel = FMath::Max(HLODLevel, CurrentHLODLevel); HLODLayer = HLODLayer->GetParentLayer(); CurrentHLODLevel++; } } } } })
```

<a id="sym-1362800"></a>

## GatherHLODLayers::__anon38cbdb8b0602::__anon38cbdb8b0702

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 301 · function

```
GatherHLODLayers::__anon38cbdb8b0602::__anon38cbdb8b0702(const FStreamingGenerationActorDescView& ActorDescView)
```

Лямбда AST · строки 301–324

```
300 Захват лямбды — [&HLODLayersLevel, WorldPartition]
302 Если (!ActorDescView.GetActorNativeClass()->IsChildOf<AWorldPartitionHLOD>())
304   Если (ActorDescView.GetActorIsHLODRelevant())
306     Объявляет — UHLODLayer* HLODLayer = Cast<UHLODLayer>(ActorDescView.GetHLODLayer().TryLoad());
309     Если (!HLODLayersLevel.Contains(HLODLayer))
312       Объявляет — int32 CurrentHLODLevel = 0;
313       Цикл с условием — while (HLODLayer != nullptr)
315         Объявляет — int32& HLODLevel = HLODLayersLevel.FindOrAdd(HLODLayer);
316         Записывает в HLODLevel значение FMath::Max(HLODLevel, CurrentHLODLevel)
318         Записывает в HLODLayer значение HLODLayer->GetParentLayer()
319         Операция — CurrentHLODLevel++
```

<a id="sym-1362801"></a>

## CreateHLODGrids

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 330 · function

```
TMap<FName,FSpatialHashRuntimeGrid> CreateHLODGrids(TMap<UHLODLayer *,int32> & InHLODLayersLevel)
```

AST с фрагментами · строки 330–379

```
332 Объявляет — TMap<FName, FSpatialHashRuntimeGrid> HLODGrids;
335 Перебор — for (const TPair<UHLODLayer*, int32>& HLODLayerLevel : InHLODLayersLevel)
337   Объявляет — UHLODLayer* HLODLayer = HLODLayerLevel.Key;
338   Объявляет — const int32 HLODLevel = HLODLayerLevel.Value;
340   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bIsSpatiallyLoaded = HLODLayer->IsSpatiallyLoaded();
342   Объявляет — const FName GridName = HLODLayer->GetRuntimeGrid(HLODLayerLevel.Value);
343   Объявляет — const int32 CellSize = HLODLayer->GetCellSize();
344   Объявляет — const double LoadingRange = HLODLayer->GetLoadingRange();
345   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
376 Вызывает HLODGrids.KeySort(FNameLexicalLess())
378 Возвращает HLODGrids
```

<a id="sym-1362802"></a>

## UpdateHLODGridsActors

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 385 · function

```
void UpdateHLODGridsActors(UWorld * World,const UActorDescContainerInstance * ContainerInstance,const TMap<FName,FSpatialHashRuntimeGrid> & HLODGrids,ISourceControlHelper * SourceControlHelper)
```

AST · строки 385–449

```
388 Объявляет — TMap<FName, ASpatialHashRuntimeGridInfo*> ExistingGridActors;
389 Цикл — for (UActorDescContainerInstance::TConstIterator<ASpatialHashRuntimeGridInfo> Iterator(ContainerInstance); Iterator; ++Iterator)
391   Если (Iterator->IsLoaded())
393     Если (ASpatialHashRuntimeGridInfo* GridActor = CastChecked<ASpatialHashRuntimeGridInfo>(Iterator->GetActor()))
395       Объявляет — const FSpatialHashRuntimeGrid* HLODGrid = HLODGrids.Find(GridActor->GridSettings.GridName);
396       Если (HLODGrid && GridActor->GridSettings.Priority && GridActor->GridSettings.HLODLayer)
398         Вызывает check(GridActor->GetContentBundleGuid() == ContainerInstance->GetContentBundleGuid())
399         Вызывает ExistingGridActors.Emplace(GridActor->GridSettings.GridName, GridActor)
406 Перебор — for (const auto& HLODGridEntry : HLODGrids)
408   Объявляет — FName GridName = HLODGridEntry.Key;
409   Объявляет — const FSpatialHashRuntimeGrid& GridSettings = HLODGridEntry.Value;
411   Объявляет — bool bDirty = false;
413   Объявляет — ASpatialHashRuntimeGridInfo* GridActor = ExistingGridActors.FindRef(GridName);
414   Если (!GridActor)
416     Объявляет — FContentBundleActivationScope ContentBndleScope(ContainerInstance->GetContentBundleGuid());
417     Объявляет — FScopedOverrideSpawningLevelMountPointObject EDLScope(ContainerInstance->GetExternalDataLayerAsset());
419     Объявляет — FActorSpawnParameters SpawnParams;
420     Записывает в SpawnParams.bCreateActorPackage значение true
421     Записывает в GridActor значение World->SpawnActor<ASpatialHashRuntimeGridInfo>(SpawnParams)
422     Записывает в bDirty значение true
424     Вызывает check(GridActor->GetContentBundleGuid() == ContainerInstance->GetContentBundleGuid())
425     Вызывает check(GridActor->GetExternalDataLayerAsset() == ContainerInstance->GetExternalDataLayerAsset())
429   Вызывает GridActor->Tags.Add(HLODGridActorInUseTag)
431   Объявляет — const FString ActorLabel = GridSettings.GridName.ToString();
432   Если (GridActor->GetActorLabel() != ActorLabel)
434     Вызывает GridActor->SetActorLabel(ActorLabel)
435     Записывает в bDirty значение true
438   Если (GridActor->GridSettings != GridSettings)
440     Записывает в GridActor->GridSettings значение GridSettings
441     Записывает в bDirty значение true
444   Если (bDirty)
446     Вызывает SavePackage(GridActor->GetPackage(), SourceControlHelper)
```

<a id="sym-1362803"></a>

## UWorldPartitionRuntimeSpatialHash::SetupHLODActors

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 451 · function

```
bool UWorldPartitionRuntimeSpatialHash::SetupHLODActors(const IStreamingGenerationContext * StreamingGenerationContext,const UWorldPartition::FSetupHLODActorsParams & Params) const
```

AST · строки 451–673

```
453 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionRuntimeSpatialHash::SetupHLODActors)
455 Объявляет — ISourceControlHelper* SourceControlHelper = Params.SourceControlHelper;
457 Объявляет — TArray<FName> NewActors;
458 Объявляет — TArray<FName> DirtyActors;
459 Объявляет — TArray<FName> DeletedActors;
461 Если (Params.bReportOnly)
463   Вызывает LogWorldPartitionRuntimeSpatialHashHLOD.SetVerbosity(ELogVerbosity::Verbose)
466 Если (!Grids.Num())
468   Вызывает UE_LOGF(LogWorldPartitionRuntimeSpatialHashHLOD, Error, "Invalid partition grids setup")
469   Возвращает false
472 Объявляет — UWorldPartition* WorldPartition = GetOuterUWorldPartition();
473 Объявляет — IStreamingGenerationContext::FActorSetContainerInstance* BaseActorSetContainerInstance = const_cast<IStreamingGenerationContext::FActorSetContainerInstance*>(StreamingGenerationContext->GetActorSetContainerForContextBaseContainerInstance());
474 Объявляет — const FStreamingGenerationContainerInstanceCollection* BaseContainerInstanceCollection = BaseActorSetContainerInstance->ContainerInstanceCollection;
477 Объявляет — TMap<UHLODLayer*, int32> HLODLayersLevels = GatherHLODLayers(StreamingGenerationContext, WorldPartition);
478 Объявляет — TArray<UHLODLayer*> HLODLayers;
479 Вызывает HLODLayersLevels.GetKeys(HLODLayers)
482 Объявляет — TGCObjectsScopeGuard<UHLODLayer> KeepHLODLayersAlive(HLODLayers);
484 Объявляет — TMap<FName, FSpatialHashRuntimeGrid> HLODGrids = CreateHLODGrids(HLODLayersLevels);
486 Объявляет — TMap<FName, int32> GridsMapping;
487 Вызывает GridsMapping.Add(NAME_None, 0)
488 Цикл — for (int32 i = 0; i < Grids.Num(); i++)
490   Объявляет — const FSpatialHashRuntimeGrid& Grid = Grids[i];
491   Вызывает check(!GridsMapping.Contains(Grid.GridName))
492   Вызывает GridsMapping.Add(Grid.GridName, i)
496 Объявляет — FHLODCreationContext Context;
497 Вызывает BaseContainerInstanceCollection->ForEachActorDescContainerInstance([&Context, WorldPartition](const UActorDescContainerInstance* ActorDescContainerInstance) { for (UActorDescContainerInstance::TConstIterator<AWorldPartitionHLOD> HLODIterator(ActorDescContainerInstance); HLODIterator; ++HLODIterator) { FWorldPartitionHandle HLODActorHandle(WorldPartition, HLODIterator->GetGuid()); Context.HLODActorDescs.Emplace(HLODIterator->GetActorName(), MoveTemp(HLODActorHandle)); } })
506 Объявляет — TArray<TArray<const IStreamingGenerationContext::FActorSetInstance*>> GridActorSetInstances;
507 Вызывает GridActorSetInstances.InsertDefaulted(0, Grids.Num())
509 Вызывает StreamingGenerationContext->ForEachActorSetInstance([&GridsMapping, &GridActorSetInstances](const IStreamingGenerationContext::FActorSetInstance& ActorSetInstance) { int32* FoundIndex = GridsMapping.Find(ActorSetInstance.RuntimeGrid); if (!FoundIndex) { //@todo_ow should this be done upstream? UE_LOGF(LogWorldPartitionRuntimeSpatialHashHLOD, Log, "Invalid partition grid '%ls' referenced by actor cluster", *ActorSetInstance.RuntimeGrid.ToString()); } int32 GridIndex = FoundIndex ? *FoundIndex : 0; GridActorSetInstances[GridIndex].Add(&ActorSetInstance); })
523 Объявляет — TMap<FName, TArray<FGuid>> GridsHLODActors;
525 Объявляет — const UDataLayerManager* DataLayerManager = WorldPartition->GetDataLayerManager();
528 Объявляет — FSpatialHashSettings HashSettings = Settings;
529 Вызывает HashSettings.UpdateSettings(*this)
531 Объявляет — auto GenerateHLODActors = [&GridsHLODActors, &BaseActorSetContainerInstance, StreamingGenerationContext, &Params, WorldPartition, DataLayerManager, &Context, SourceControlHelper, &NewActors, &DirtyActors, &HashSettings, this] (const FSpatialHashRuntimeGrid& RuntimeGrid, uint32 HLODLevel, const TArray<const IStreamingGenerationContext::FActorSetInstance*>& ActorSetInstances) { // Generate HLODs for this grid TArray<FGuid> HLODActors = GenerateHLODActorsForGrid(WorldPartition, StreamingGenerationContext, Params, RuntimeGrid, HLODLevel, Context, SourceControlHelper, ActorSetInstances, NewActors, DirtyActors, HashSettings); for (const FGuid& HLODActorGuid : HLODActors) { if (!Params.bReportOnly) { FWorldPartitionActorDescInstance* HLODActorDescInstance = WorldPartition->GetActorDescInstance(HLODActorGuid); check(HLODActorDescInstance); FStreamingGenerationActorDescViewMap* NonConstActorDescViewMap = const_cast<FStreamingGenerationActorDescViewMap*>(BaseActorSetContainerInstance->ActorDescViewMap); FStreamingGenerationActorDescView* ActorDescView = NonConstActorDescViewMap->Emplace(HLODActorDescInstance); FDataLayerInstanceNames RuntimeDataLayerInstanceNames; if (FDataLayerUtils::ResolveRuntimeDataLayerInstanceNames(DataLayerManager, *ActorDescView, *BaseActorSetContainerInstance->DataLayerResolvers, RuntimeDataLayerInstanceNames)) { ActorDescView->SetRuntimeDataLayerInstanceNames(RuntimeDataLayerInstanceNames); } GridsHLODActors.FindOrAdd(ActorDescView->GetRuntimeGrid()).Add(HLODActorGuid); } } };
558 Цикл — for (int32 GridIndex = 0; GridIndex < Grids.Num(); GridIndex++)
561   Вызывает GenerateHLODActors(Grids[GridIndex], 0, GridActorSetInstances[GridIndex])
565 Цикл — for (auto It = HLODGrids.CreateIterator(); It; ++It)
567   Объявляет — const FName HLODGridName = It.Key();
570   Если (!GridsHLODActors.Contains(HLODGridName))
572     Вызывает It.RemoveCurrent()
573     Переходит к следующей итерации — continue;
577   Объявляет — TArray<IStreamingGenerationContext::FActorSetInstance> HLODActorSetInstances;
578   Объявляет — TArray<const IStreamingGenerationContext::FActorSetInstance*> HLODActorSetInstancePtrs;
579   Вызывает HLODActorSetInstances.Reserve(GridsHLODActors[HLODGridName].Num())
580   Вызывает HLODActorSetInstancePtrs.Reserve(GridsHLODActors[HLODGridName].Num())
581   Вызывает BaseActorSetContainerInstance->ActorSets.Reserve(BaseActorSetContainerInstance->ActorSets.Num() + GridsHLODActors[HLODGridName].Num())
583   Перебор — for (const FGuid& HLODActorGuid : GridsHLODActors[HLODGridName])
585     Объявляет — const FStreamingGenerationActorDescView& HLODActorDescView = BaseActorSetContainerInstance->ActorDescViewMap->FindByGuidChecked(HLODActorGuid);
587     Объявляет — IStreamingGenerationContext::FActorSetInstance& NewHLODActorSetInstance = HLODActorSetInstances.Emplace_GetRef();
589     Записывает в NewHLODActorSetInstance.Bounds значение HLODActorDescView.GetRuntimeBounds()
590     Записывает в NewHLODActorSetInstance.RuntimeGrid значение HLODActorDescView.GetRuntimeGrid()
591     Записывает в NewHLODActorSetInstance.bIsSpatiallyLoaded значение HLODActorDescView.GetIsSpatiallyLoaded()
592     Если (DataLayerManager)
594       Записывает в NewHLODActorSetInstance.DataLayers значение DataLayerManager->GetRuntimeDataLayerInstances(HLODActorDescView.GetRuntimeDataLayerInstanceNames().ToArray())
596     Записывает в NewHLODActorSetInstance.ContentBundleID значение BaseContainerInstanceCollection->GetContentBundleGuid()
597     Записывает в NewHLODActorSetInstance.ActorSetContainerInstance значение BaseActorSetContainerInstance
598     Записывает в NewHLODActorSetInstance.ActorSet значение BaseActorSetContainerInstance->ActorSets.Add_GetRef(MakeUnique<IStreamingGenerationContext::FActorSet>()).Get()
599     Вызывает const_cast<IStreamingGenerationContext::FActorSet*>(NewHLODActorSetInstance.ActorSet)->Actors.Add(HLODActorDescView.GetGuid())
601     Вызывает HLODActorSetInstancePtrs.Add(&NewHLODActorSetInstance)
602   Операция — ;
606   Вызывает GenerateHLODActors(HLODGrids[HLODGridName], HLODLayersLevels[HLODGrids[HLODGridName].HLODLayer] + 1, HLODActorSetInstancePtrs)
609 Объявляет — auto DeleteHLODActor = [&SourceControlHelper, WorldPartition](FWorldPartitionHandle ActorHandle) { FWorldPartitionActorDescInstance* ActorDescInstance = *ActorHandle; check(ActorDescInstance); DeletePackage(WorldPartition, ActorDescInstance, SourceControlHelper); };
618 Перебор — for (const auto& HLODActorPair : Context.HLODActorDescs)
620   Объявляет — FHLODCreationFilterContext FilterContext;
621   Записывает в FilterContext.Bounds значение HLODActorPair.Value->GetRuntimeBounds()
622   Объявляет — const bool bPassesAllFilters = UE::HLOD::CreationFilter::PassesFilters(Params.Filters, FilterContext);
624   Если (bPassesAllFilters)
626     Вызывает DeletedActors.Add(HLODActorPair.Key)
628     Если (!Params.bReportOnly)
630       Если (Params.bSaveActors)
632         Вызывает DeleteHLODActor(HLODActorPair.Value)
634       Иначе
636         Объявляет — FWorldPartitionReference HLODActorRef = HLODActorPair.Value.ToReference();
637         Объявляет — AWorldPartitionHLOD* HLODActor = CastChecked<AWorldPartitionHLOD>(HLODActorRef.GetActor());
639         Вызывает ResetLoaders(HLODActor)
640         Вызывает WorldPartition->GetWorld()->EditorDestroyActor(HLODActor, /*bShouldModifyLevel=*/false)
641         Вызывает WorldPartition->OnPackageDeleted(HLODActor->GetPackage())
642         Вызывает HLODActor->UObject::Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
648 Если (!Params.bReportOnly)
650   Вызывает BaseContainerInstanceCollection->ForEachActorDescContainerInstance([this, &HLODGrids, &SourceControlHelper](const UActorDescContainerInstance* ActorDescContainerInstance) { // Create/destroy HLOD grid actors UpdateHLODGridsActors(GetWorld(), ActorDescContainerInstance, HLODGrids, SourceControlHelper); })
657 Объявляет — auto DumpActorsStats = [](const TCHAR* StatType, const TArray<FName>& Actors) { UE_LOGF(LogWorldPartitionRuntimeSpatialHashHLOD, Display, "\t%ls actors (%d):", StatType, Actors.Num()); for (FName ActorName : Actors) { UE_LOGF(LogWorldPartitionRuntimeSpatialHashHLOD, Display, "\t\t%ls:", *ActorName.ToString()); } };
666 Вызывает UE_LOGF(LogWorldPartitionRuntimeSpatialHashHLOD, Display, "SetupHLODActors stats:")
668 Вызывает DumpActorsStats(TEXT("New"), NewActors)
669 Вызывает DumpActorsStats(TEXT("Dirty"), DirtyActors)
670 Вызывает DumpActorsStats(TEXT("Deleted"), DeletedActors)
672 Возвращает true
```

<a id="sym-1362804"></a>

## UWorldPartitionRuntimeSpatialHash::SetupHLODActors::__anon38cbdb8b0802

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 498 · function

```
UWorldPartitionRuntimeSpatialHash::SetupHLODActors::__anon38cbdb8b0802(const UActorDescContainerInstance* ActorDescContainerInstance)
```

Лямбда AST · строки 498–504

```
497 Захват лямбды — [&Context, WorldPartition]
499 Цикл — for (UActorDescContainerInstance::TConstIterator<AWorldPartitionHLOD> HLODIterator(ActorDescContainerInstance); HLODIterator; ++HLODIterator)
501   Объявляет — FWorldPartitionHandle HLODActorHandle(WorldPartition, HLODIterator->GetGuid());
502   Вызывает Context.HLODActorDescs.Emplace(HLODIterator->GetActorName(), MoveTemp(HLODActorHandle))
```

<a id="sym-1362805"></a>

## UWorldPartitionRuntimeSpatialHash::SetupHLODActors::__anon38cbdb8b0902

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 510 · function

```
UWorldPartitionRuntimeSpatialHash::SetupHLODActors::__anon38cbdb8b0902(const IStreamingGenerationContext::FActorSetInstance& ActorSetInstance)
```

Лямбда AST · строки 510–520

```
509 Захват лямбды — [&GridsMapping, &GridActorSetInstances]
511 Объявляет — int32* FoundIndex = GridsMapping.Find(ActorSetInstance.RuntimeGrid);
512 Если (!FoundIndex)
515   Вызывает UE_LOGF(LogWorldPartitionRuntimeSpatialHashHLOD, Log, "Invalid partition grid '%ls' referenced by actor cluster", *ActorSetInstance.RuntimeGrid.ToString())
518 Объявляет — int32 GridIndex = FoundIndex ? *FoundIndex : 0;
519 Вызывает GridActorSetInstances[GridIndex].Add(&ActorSetInstance)
```

<a id="sym-1362806"></a>

## UWorldPartitionRuntimeSpatialHash::SetupHLODActors::__anon38cbdb8b0a02

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 533 · function

```
UWorldPartitionRuntimeSpatialHash::SetupHLODActors::__anon38cbdb8b0a02(const FSpatialHashRuntimeGrid& RuntimeGrid, uint32 HLODLevel, const TArray<const IStreamingGenerationContext::FActorSetInstance*>& ActorSetInstances)
```

Лямбда AST · строки 533–555

```
531 Захват лямбды — [&GridsHLODActors, &BaseActorSetContainerInstance, StreamingGenerationContext, &Params, WorldPartition, DataLayerManager, &Context, SourceControlHelper, &NewActors, &DirtyActors, &HashSettings, this]
535 Объявляет — TArray<FGuid> HLODActors = GenerateHLODActorsForGrid(WorldPartition, StreamingGenerationContext, Params, RuntimeGrid, HLODLevel, Context, SourceControlHelper, ActorSetInstances, NewActors, DirtyActors, HashSettings);
537 Перебор — for (const FGuid& HLODActorGuid : HLODActors)
539   Если (!Params.bReportOnly)
541     Объявляет — FWorldPartitionActorDescInstance* HLODActorDescInstance = WorldPartition->GetActorDescInstance(HLODActorGuid);
542     Вызывает check(HLODActorDescInstance)
543     Объявляет — FStreamingGenerationActorDescViewMap* NonConstActorDescViewMap = const_cast<FStreamingGenerationActorDescViewMap*>(BaseActorSetContainerInstance->ActorDescViewMap);
544     Объявляет — FStreamingGenerationActorDescView* ActorDescView = NonConstActorDescViewMap->Emplace(HLODActorDescInstance);
546     Объявляет — FDataLayerInstanceNames RuntimeDataLayerInstanceNames;
547     Если (FDataLayerUtils::ResolveRuntimeDataLayerInstanceNames(DataLayerManager, *ActorDescView, *BaseActorSetContainerInstance->DataLayerResolvers, RuntimeDataLayerInstanceNames))
549       Вызывает ActorDescView->SetRuntimeDataLayerInstanceNames(RuntimeDataLayerInstanceNames)
552     Вызывает GridsHLODActors.FindOrAdd(ActorDescView->GetRuntimeGrid()).Add(HLODActorGuid)
```

<a id="sym-1362807"></a>

## UWorldPartitionRuntimeSpatialHash::SetupHLODActors::__anon38cbdb8b0b02

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 610 · function

```
UWorldPartitionRuntimeSpatialHash::SetupHLODActors::__anon38cbdb8b0b02(FWorldPartitionHandle ActorHandle)
```

Лямбда AST · строки 610–615

```
609 Захват лямбды — [&SourceControlHelper, WorldPartition]
611 Объявляет — FWorldPartitionActorDescInstance* ActorDescInstance = *ActorHandle;
612 Вызывает check(ActorDescInstance)
614 Вызывает DeletePackage(WorldPartition, ActorDescInstance, SourceControlHelper)
```

<a id="sym-1362808"></a>

## UWorldPartitionRuntimeSpatialHash::SetupHLODActors::__anon38cbdb8b0c02

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 651 · function

```
UWorldPartitionRuntimeSpatialHash::SetupHLODActors::__anon38cbdb8b0c02(const UActorDescContainerInstance* ActorDescContainerInstance)
```

Лямбда AST · строки 651–654

```
650 Захват лямбды — [this, &HLODGrids, &SourceControlHelper]
653 Вызывает UpdateHLODGridsActors(GetWorld(), ActorDescContainerInstance, HLODGrids, SourceControlHelper)
```

<a id="sym-1362809"></a>

## UWorldPartitionRuntimeSpatialHash::SetupHLODActors::__anon38cbdb8b0d02

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 658 · function

```
UWorldPartitionRuntimeSpatialHash::SetupHLODActors::__anon38cbdb8b0d02(const TCHAR* StatType, const TArray<FName>& Actors)
```

Лямбда AST · строки 658–664

```
657 Захват лямбды — []
659 Вызывает UE_LOGF(LogWorldPartitionRuntimeSpatialHashHLOD, Display, "\t%ls actors (%d):", StatType, Actors.Num())
660 Перебор — for (FName ActorName : Actors)
662   Вызывает UE_LOGF(LogWorldPartitionRuntimeSpatialHashHLOD, Display, "\t\t%ls:", *ActorName.ToString())
```

<a id="sym-1362810"></a>

## UWorldPartitionRuntimeSpatialHash::PreSetupHLODActors

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 675 · function

```
void UWorldPartitionRuntimeSpatialHash::PreSetupHLODActors(const UWorldPartition * InWorldPartition,const UWorldPartition::FSetupHLODActorsParams & InParams) const
```

AST · строки 675–688

```
677 Если (!InParams.bReportOnly)
680   Цикл — for (FActorDescContainerInstanceCollection::TConstIterator<ASpatialHashRuntimeGridInfo> Iterator(InWorldPartition); Iterator; ++Iterator)
682     Если (ASpatialHashRuntimeGridInfo* SpatialHashRuntimeGridInfo = Cast<ASpatialHashRuntimeGridInfo>(Iterator->GetActor()))
684       Вызывает SpatialHashRuntimeGridInfo->Tags.Remove(HLODGridActorInUseTag)
```

<a id="sym-1362811"></a>

## UWorldPartitionRuntimeSpatialHash::PostSetupHLODActors

Source/Runtime/Engine/Private/WorldPartition/RuntimeSpatialHash/RuntimeSpatialHashHLOD.cpp, строка 690 · function

```
void UWorldPartitionRuntimeSpatialHash::PostSetupHLODActors(const UWorldPartition * InWorldPartition,const UWorldPartition::FSetupHLODActorsParams & InParams) const
```

AST · строки 690–715

```
692 Если (!InParams.bReportOnly)
695   Цикл — for (FActorDescContainerInstanceCollection::TConstIterator<ASpatialHashRuntimeGridInfo> Iterator(InWorldPartition); Iterator; ++Iterator)
697     Если (ASpatialHashRuntimeGridInfo* SpatialHashRuntimeGridInfo = Cast<ASpatialHashRuntimeGridInfo>(Iterator->GetActor()))
699       Если (!SpatialHashRuntimeGridInfo->ActorHasTag(HLODGridActorInUseTag))
701         Объявляет — FString PackageName = Iterator->GetActorPackage().ToString();
702         Объявляет — bool bDeleted = InParams.SourceControlHelper->Delete(SpatialHashRuntimeGridInfo->GetPackage());
703         Если (bDeleted)
705           Вызывает UE_LOGF(LogWorldPartitionRuntimeSpatialHashHLOD, Display, "Deleting %ls...", *PackageName)
707         Иначе
709           Вызывает UE_LOGF(LogWorldPartitionRuntimeSpatialHashHLOD, Error, "Failed to delete %ls", *PackageName)
```

<a id="sym-1362812"></a>

## AMapBuildDataActor::AMapBuildDataActor

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 17 · function

```
AMapBuildDataActor::AMapBuildDataActor(class FObjectInitializer const & ObjectInitializer)
```

AST · строки 17–21

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в bAddedToWorld значение false
```

<a id="sym-1362813"></a>

## AMapBuildDataActor::PostLoad

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 23 · function

```
void AMapBuildDataActor::PostLoad()
```

AST · строки 23–37

```
25 Вызывает Super::PostLoad()
27 Если (BuildData)
29   Вызывает BuildData->SetupLightmapResourceClusters()
32 Если (UWorld* World = GetWorld())
35   Вызывает InitializeRenderingResources()
```

<a id="sym-1362814"></a>

## AMapBuildDataActor::PostUnregisterAllComponents

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 39 · function

```
void AMapBuildDataActor::PostUnregisterAllComponents()
```

AST · строки 39–45

```
41 Вызывает RemoveFromWorldMapBuildData()
42 Вызывает ReleaseRenderingResources()
44 Вызывает Super::PostUnregisterAllComponents()
```

<a id="sym-1362815"></a>

## AMapBuildDataActor::BeginDestroy

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 47 · function

```
void AMapBuildDataActor::BeginDestroy()
```

AST · строки 47–53

```
49 Вызывает check(!bAddedToWorld)
50 Вызывает ReleaseRenderingResources()
52 Вызывает Super::BeginDestroy()
```

<a id="sym-1362816"></a>

## AMapBuildDataActor::PreDuplicateFromRoot

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 56 · function

```
void AMapBuildDataActor::PreDuplicateFromRoot(FObjectDuplicationParameters & DupParams)
```

AST · строки 56–68

```
58 Вызывает Super::PreDuplicateFromRoot(DupParams)
60 Если (DupParams.DuplicateMode == EDuplicateMode::PIE)
62   Если (BuildData)
65     Вызывает DupParams.DuplicationSeed.Emplace(BuildData, BuildData)
```

<a id="sym-1362817"></a>

## AMapBuildDataActor::PreRegisterAllComponents

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 71 · function

```
void AMapBuildDataActor::PreRegisterAllComponents()
```

AST · строки 71–77

```
73 Вызывает Super::PreRegisterAllComponents()
75 Вызывает AddToWorldMapBuildData()
76 Вызывает InitializeRenderingResources()
```

<a id="sym-1362818"></a>

## AMapBuildDataActor::AddToWorldMapBuildData

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 79 · function

```
void AMapBuildDataActor::AddToWorldMapBuildData()
```

AST · строки 79–94

```
81 Объявляет — UWorld* World = GetWorld();
82 Если (BuildData && !bAddedToWorld)
84   Вызывает check(World)
85   Если (UMapBuildDataRegistry* Registry = World->PersistentLevel->MapBuildData)
87     Ветка препроцессора — #if WITH_EDITOR
89       Вызывает Registry->RedirectToRegistry(ActorInstances, BuildData)
91     Записывает в bAddedToWorld значение true
```

<a id="sym-1362819"></a>

## AMapBuildDataActor::RemoveFromWorldMapBuildData

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 96 · function

```
void AMapBuildDataActor::RemoveFromWorldMapBuildData()
```

AST · строки 96–110

```
98 Если (BuildData && bAddedToWorld && GetWorld())
100   Если (UMapBuildDataRegistry* Registry = GetWorld()->PersistentLevel->MapBuildData)
102     Ветка препроцессора — #if WITH_EDITOR
103       Вызывает Registry->RemoveRedirect(ActorInstances, BuildData)
104       Ветка препроцессора — #else
105         Вызывает Registry->RemoveRegistry(BuildData)
107     Записывает в bAddedToWorld значение false
```

<a id="sym-1362820"></a>

## AMapBuildDataActor::GetActorBounds

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 112 · function

```
void AMapBuildDataActor::GetActorBounds(bool bOnlyCollidingComponents,FVector & OutOrigin,FVector & OutBoxExtent,bool bIncludeFromChildActors) const
```

AST · строки 112–120

```
114 Вызывает Super::GetActorBounds(bOnlyCollidingComponents, OutOrigin, OutBoxExtent, bIncludeFromChildActors)
116 Если (!bOnlyCollidingComponents)
118   Вызывает ActorBounds.GetCenterAndExtents(OutOrigin, OutBoxExtent)
```

<a id="sym-1362821"></a>

## AMapBuildDataActor::LinkToActor

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 122 · function

```
void AMapBuildDataActor::LinkToActor(AActor * Actor)
```

Выполняет присваивание ForceLinkToActor из Actor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 122–125

```
124 Записывает в ForceLinkToActor значение Actor
```

<a id="sym-1362822"></a>

## AMapBuildDataActor::GetBuildData

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 127 · function

```
UMapBuildDataRegistry * AMapBuildDataActor::GetBuildData(bool bCreateIfNotFound)
```

AST · строки 127–136

```
129 Если (bCreateIfNotFound && !BuildData)
131   Записывает в BuildData значение NewObject<UMapBuildDataRegistry>(this, FName(FString::Printf(TEXT("MapBuildData_%s"), *CellPackage.ToString())))
132   Вызывает MarkPackageDirty()
135 Возвращает BuildData
```

<a id="sym-1362823"></a>

## AMapBuildDataActor::SetBuildData

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 138 · function

```
void AMapBuildDataActor::SetBuildData(UMapBuildDataRegistry * MapBuildData)
```

AST · строки 138–150

```
140 Вызывает check(!BuildData || (BuildData == MapBuildData))
142 Если (MapBuildData->GetOuter() != this)
144   Вызывает check(MapBuildData->GetOuter() == GetWorld()->PersistentLevel->MapBuildData)
145   Вызывает MapBuildData->Rename(nullptr, this, REN_DontCreateRedirectors)
146   Вызывает MapBuildData->ClearFlags(RF_Standalone)
149 Записывает в BuildData значение MapBuildData
```

<a id="sym-1362824"></a>

## AMapBuildDataActor::InitializeRenderingResources

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 152 · function

```
void AMapBuildDataActor::InitializeRenderingResources()
```

AST · строки 152–162

```
154 Если (GetWorld() && FApp::CanEverRender())
156   Если (GetWorld()->Scene && BuildData)
158     Вызывает BuildData->SetupLightmapResourceClusters()
159     Вызывает BuildData->InitializeClusterRenderingResources(GetWorld()->Scene->GetFeatureLevel())
```

<a id="sym-1362825"></a>

## AMapBuildDataActor::ReleaseRenderingResources

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 164 · function

```
void AMapBuildDataActor::ReleaseRenderingResources()
```

AST · строки 164–173

```
167 Если (GetWorld() && FApp::CanEverRender())
169   Если (GetWorld()->Scene && BuildData)
```

<a id="sym-1362826"></a>

## AMapBuildDataActor::CreateClassActorDesc

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 176 · function

```
TUniquePtr<class FWorldPartitionActorDesc> AMapBuildDataActor::CreateClassActorDesc() const
```

AST · строки 176–179

```
178 Возвращает TUniquePtr<FWorldPartitionActorDesc>(new FMapBuildDataActorDesc())
```

<a id="sym-1362827"></a>

## AMapBuildDataActor::GetStreamingBounds

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 181 · function

```
void AMapBuildDataActor::GetStreamingBounds(FBox & OutRuntimeBounds,FBox & OutEditorBounds) const
```

AST · строки 181–187

```
183 Объявляет — FBox Bounds;
184 Вызывает check(ActorBounds.IsValid)
186 Записывает в OutRuntimeBounds значение OutEditorBounds = ActorBounds
```

<a id="sym-1362828"></a>

## AMapBuildDataActor::SetBounds

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 189 · function

```
void AMapBuildDataActor::SetBounds(FBox & Bounds)
```

AST · строки 189–193

```
191 Вызывает check(Bounds.IsValid)
192 Записывает в ActorBounds значение Bounds
```

<a id="sym-1362829"></a>

## FMapBuildDataActorDesc::FMapBuildDataActorDesc

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 195 · function

```
FMapBuildDataActorDesc::FMapBuildDataActorDesc()
```

AST · строки 195–197

```
196 Пустое тело функции.
```

<a id="sym-1362830"></a>

## FMapBuildDataActorDesc::Init

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 199 · function

```
void FMapBuildDataActorDesc::Init(const AActor * InActor)
```

AST · строки 199–206

```
201 Вызывает FWorldPartitionActorDesc::Init(InActor)
203 Объявляет — const AMapBuildDataActor* MapBuildDataActor = CastChecked<const AMapBuildDataActor>(InActor);
205 Записывает в CellPackage значение MapBuildDataActor->CellPackage
```

<a id="sym-1362831"></a>

## FMapBuildDataActorDesc::Equals

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 208 · function

```
bool FMapBuildDataActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

AST · строки 208–216

```
210 Если (FWorldPartitionActorDesc::Equals(Other))
212   Объявляет — const FMapBuildDataActorDesc& MapBuildDataActorDesc = *(FMapBuildDataActorDesc*)Other;
213   Возвращает CellPackage == MapBuildDataActorDesc.CellPackage
215 Возвращает false
```

<a id="sym-1362832"></a>

## FMapBuildDataActorDesc::Serialize

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 218 · function

```
void FMapBuildDataActorDesc::Serialize(FArchive & Ar)
```

AST · строки 218–226

```
220 Вызывает FWorldPartitionActorDesc::Serialize(Ar)
222 Если (!bIsDefaultActorDesc)
224   Операция — Ar << CellPackage
```

<a id="sym-1362833"></a>

## FMapBuildDataActorDesc::IsRuntimeRelevant

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/MapBuildDataActor.cpp, строка 228 · function

```
bool FMapBuildDataActorDesc::IsRuntimeRelevant(const FWorldPartitionActorDescInstance * InActorDescInstance) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 228–231

```
230 Возвращает true
```

<a id="sym-1362834"></a>

## FVolumetricLightMapGridDesc::Initialize

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/VolumetricLightmapGrid.cpp, строка 23 · function

```
void FVolumetricLightMapGridDesc::Initialize(UWorld * InWorld,const FBox & InBounds)
```

AST · строки 23–78

```
26 Записывает в Guid значение FGuid::NewGuid()
28 Объявляет — FVector::FReal VLMCellSize = InWorld->GetWorldSettings()->LightmassSettings.VolumetricLightmapLoadingCellSize;
29 Объявляет — FVector::FReal VLMDetailCellSize = InWorld->GetWorldSettings()->LightmassSettings.VolumetricLightmapDetailCellSize;
31 Объявляет — int VLMBrickSize = 4;
32 Объявляет — int VLMMaxRefinementLevels = 3;
34 Вызывает GConfig->GetInt(TEXT("DevOptions.VolumetricLightmaps"), TEXT("BrickSize"), VLMBrickSize, GLightmassIni)
35 Вызывает GConfig->GetInt(TEXT("DevOptions.VolumetricLightmaps"), TEXT("MaxRefinementLevels"), VLMMaxRefinementLevels, GLightmassIni)
37 Записывает в VLMMaxRefinementLevels значение FMath::Clamp(VLMMaxRefinementLevels, 1, 6)
39 Объявляет — const int32 BrickSizeLog2 = FMath::FloorLog2(VLMBrickSize);
40 Объявляет — const int32 DetailCellsPerTopLevelBrick = 1 << (VLMMaxRefinementLevels * BrickSizeLog2);
44 Записывает в VLMCellSize значение FMath::CeilToDouble(VLMCellSize / (VLMDetailCellSize*VLMBrickSize)) * (VLMDetailCellSize*VLMBrickSize)
46 Объявляет — FVector VLMCellMinExtent = FVector(0, 0, InBounds.Min.Z);
47 Объявляет — FVector VLMCellMaxExtent = FVector(VLMCellSize, VLMCellSize, InBounds.Max.Z);
49 Объявляет — FIntVector2 VLMGridMin = FIntVector2(FMath::FloorToInt(InBounds.Min.X / VLMCellSize), FMath::FloorToInt(InBounds.Min.Y / VLMCellSize));
50 Объявляет — FIntVector2 VLMGridMax = FIntVector2(FMath::CeilToInt(InBounds.Max.X / VLMCellSize), FMath::CeilToInt(InBounds.Max.Y / VLMCellSize));
53 Записывает в DetailCellSize значение VLMDetailCellSize
54 Записывает в BrickSize значение VLMDetailCellSize * VLMBrickSize
55 Записывает в CellSize значение VLMCellSize
57 Записывает в GridBounds значение FBox(FVector(VLMGridMin.X * VLMCellSize, VLMGridMin.Y * VLMCellSize, InBounds.Min.Z) , FVector(VLMGridMax.X * VLMCellSize, VLMGridMax.Y * VLMCellSize, InBounds.Max.Z))
62 Вызывает Cells.Reset()
63 Вызывает Cells.SetNum((VLMGridMax.X - VLMGridMin.X) * (VLMGridMax.Y - VLMGridMin.Y))
65 Объявляет — uint32 CellID = 0;
67 Цикл — for (int i = VLMGridMin.X; i < VLMGridMax.X; i++)
69   Цикл — for (int j = VLMGridMin.Y; j < VLMGridMax.Y; j++)
71     Объявляет — FVector CellPosition (i * VLMCellSize, j * VLMCellSize, 0);
73     Записывает в Cells[CellID].Bounds значение FBox(CellPosition + VLMCellMinExtent, CellPosition + VLMCellMaxExtent)
74     Записывает в Cells[CellID].CellID значение CellID
75     Операция — CellID++
```

<a id="sym-1362835"></a>

## FVolumetricLightMapGridDesc::GetCell

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/VolumetricLightmapGrid.cpp, строка 81 · function

```
FVolumetricLightMapGridCell * FVolumetricLightMapGridDesc::GetCell(FGuid CellGuid) const
```

AST · строки 81–94

```
83 Вызывает check(IsValid())
85 Перебор — for (const FVolumetricLightMapGridCell& Cell : Cells)
87   Если (GetCellGuid(Cell.CellID) == CellGuid)
89     Возвращает const_cast<FVolumetricLightMapGridCell*>(&Cell)
93 Возвращает nullptr
```

<a id="sym-1362836"></a>

## FVolumetricLightMapGridDesc::GetCell

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/VolumetricLightmapGrid.cpp, строка 96 · function

```
FVolumetricLightMapGridCell * FVolumetricLightMapGridDesc::GetCell(const FVector & InPosition) const
```

AST · строки 96–109

```
98 Вызывает check(IsValid())
100 Перебор — for (const FVolumetricLightMapGridCell& Cell : Cells)
102   Если (Cell.Bounds.IsInsideOrOn(InPosition))
104     Возвращает const_cast<FVolumetricLightMapGridCell*>(&Cell)
108 Возвращает nullptr
```

<a id="sym-1362837"></a>

## FVolumetricLightMapGridDesc::GetCellGuid

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/VolumetricLightmapGrid.cpp, строка 111 · function

```
FGuid FVolumetricLightMapGridDesc::GetCellGuid(uint32 CellID) const
```

AST · строки 111–114

```
113 Возвращает FGuid::Combine(Guid, FGuid(CellID, CellID, CellID, CellID))
```

<a id="sym-1362838"></a>

## FVolumetricLightMapGridDesc::GetPrecomputedVolumetricLightmapBuildData

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/VolumetricLightmapGrid.cpp, строка 116 · function

```
FPrecomputedVolumetricLightmapData * FVolumetricLightMapGridDesc::GetPrecomputedVolumetricLightmapBuildData(FGuid LevelId) const
```

AST · строки 116–126

```
118 Ветка препроцессора — #if WITH_EDITOR
119   Если (FVolumetricLightMapGridCell* Cell = GetCell(LevelId))
121     Возвращает Cell->EditorData
125 Возвращает nullptr
```

<a id="sym-1362839"></a>

## FVolumetricLightMapGridDesc::GetOrCreatePrecomputedVolumetricLightmapBuildData

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/VolumetricLightmapGrid.cpp, строка 129 · function

```
FPrecomputedVolumetricLightmapData * FVolumetricLightMapGridDesc::GetOrCreatePrecomputedVolumetricLightmapBuildData(FGuid LevelId)
```

AST · строки 129–144

```
131 Ветка препроцессора — #if WITH_EDITOR
132   Объявляет — FVolumetricLightMapGridCell* Cell = GetCell(LevelId);
133   Вызывает check(Cell)
135   Если (!Cell->EditorData)
137     Записывает в Cell->EditorData значение new FPrecomputedVolumetricLightmapData()
140   Возвращает Cell->EditorData
141   Ветка препроцессора — #else
142     Возвращает nullptr
```

<a id="sym-1362840"></a>

## FVolumetricLightMapGridDesc::GetIntersectingCells

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/VolumetricLightmapGrid.cpp, строка 147 · function

```
TArray<FVolumetricLightMapGridCell * > FVolumetricLightMapGridDesc::GetIntersectingCells(const FBox & InBounds,bool bInWithData)
```

AST · строки 147–166

```
149 Объявляет — TArray<FVolumetricLightMapGridCell*> IntersectingCells;
151 Перебор — for (FVolumetricLightMapGridCell& Cell : Cells)
153   Ветка препроцессора — #if WITH_EDITOR
154     Объявляет — bool bCellHasData = Cell.BulkData.GetElementCount() || Cell.EditorData;
155     Ветка препроцессора — #else
156       Объявляет — bool bCellHasData = Cell.BulkData.GetElementCount() > 0;
159   Если (Cell.Bounds.Intersect(InBounds) && (bCellHasData || !bInWithData) )
161     Вызывает IntersectingCells.Add(&Cell)
165 Возвращает IntersectingCells
```

<a id="sym-1362841"></a>

## FVolumetricLightMapGridDesc::SerializeBulkData

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/VolumetricLightmapGrid.cpp, строка 168 · function

```
void FVolumetricLightMapGridDesc::SerializeBulkData(FArchive & Ar,UObject * Owner)
```

AST · строки 168–174

```
170 Перебор — for (FVolumetricLightMapGridCell& Cell : Cells)
172   Вызывает Cell.BulkData.Serialize(Ar, Owner)
```

<a id="sym-1362842"></a>

## FVolumetricLightMapGridDesc::InitializeBulkData

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/VolumetricLightmapGrid.cpp, строка 178 · function

```
void FVolumetricLightMapGridDesc::InitializeBulkData()
```

AST · строки 178–194

```
180 Перебор — for (FVolumetricLightMapGridCell& Cell : Cells)
182   Вызывает Cell.BulkData.SetBulkDataFlags(BULKDATA_Force_NOT_InlinePayload)
184   Если (!Cell.EditorData)
186     Вызывает Cell.BulkData.RemoveBulkData()
187     Переходит к следующей итерации — continue;
190   Объявляет — FVersionedBulkDataWriter Ar(Cell.BulkData, true);
191   Объявляет — FPrecomputedVolumetricLightmapData* LightmapData = Cell.EditorData;
192   Операция — Ar << LightmapData
```

<a id="sym-1362843"></a>

## FVolumetricLightMapGridDesc::LoadVolumetricLightMapCell

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/VolumetricLightmapGrid.cpp, строка 197 · function

```
void FVolumetricLightMapGridDesc::LoadVolumetricLightMapCell(FVolumetricLightMapGridCell & Cell,FPrecomputedVolumetricLightmapData * & OutData)
```

AST · строки 197–204

```
199 Если (Cell.BulkData.GetElementCount())
201   Объявляет — FVersionedBulkDataReader Ar(Cell.BulkData, true);
202   Операция — Ar << OutData
```

<a id="sym-1362844"></a>

## FVolumetricLightMapGridDesc::GetCellDesc

Source/Runtime/Engine/Private/WorldPartition/StaticLightingData/VolumetricLightmapGrid.cpp, строка 206 · function

```
FString FVolumetricLightMapGridDesc::GetCellDesc(FGuid CellGuid) const
```

AST · строки 206–214

```
208 Если (FVolumetricLightMapGridCell* Cell = GetCell(CellGuid))
210   Возвращает FString::Printf(TEXT("Cell: %i (%s -> %s)"), Cell->CellID, *Cell->Bounds.Min.ToString(), *Cell->Bounds.Max.ToString())
213 Возвращает FString()
```

<a id="sym-1362845"></a>

## WorldPartition::OnVisibilityTransactionCVarChanged

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 82 · function

```
void WorldPartition::OnVisibilityTransactionCVarChanged(IConsoleVariable * CVar)
```

AST · строки 82–95

```
84 Если (GEngine)
86   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
88     Объявляет — UWorld* World = Context.World();
89     Если (World && World->IsGameWorld())
91       Вызывает World->InvalidateVisiblityTransactionRequestCachedVariables()
```

<a id="sym-1362846"></a>

## GetDataLayersDumpString

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 163 · function

```
TMap<FName,FString> GetDataLayersDumpString(const UWorldPartition * WorldPartition)
```

AST · строки 163–174

```
165 Объявляет — TMap<FName, FString> DataLayersDumpString;
166 Объявляет — const UDataLayerManager* DataLayerManager = WorldPartition->GetDataLayerManager();
167 Вызывает DataLayerManager->ForEachDataLayerInstance([&DataLayersDumpString](const UDataLayerInstance* DataLayerInstance) { DataLayersDumpString.FindOrAdd(DataLayerInstance->GetFName()) = FString::Format(TEXT("{0}{1})"), { DataLayerInstance->GetDataLayerShortName(), DataLayerInstance->GetFName().ToString() }); return true; })
173 Возвращает DataLayersDumpString
```

<a id="sym-1362847"></a>

## GetDataLayersDumpString::__anona0e558cb0102

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 168 · function

```
GetDataLayersDumpString::__anona0e558cb0102(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 168–171

```
167 Захват лямбды — [&DataLayersDumpString]
169 Записывает в DataLayersDumpString.FindOrAdd(DataLayerInstance->GetFName()) значение FString::Format(TEXT("{0}{1})"), { DataLayerInstance->GetDataLayerShortName(), DataLayerInstance->GetFName().ToString() })
170 Возвращает true
```

<a id="sym-1362848"></a>

## GetActorDescDumpString

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 176 · function

```
FString GetActorDescDumpString(const FWorldPartitionActorDescInstance * ActorDescInstance,const TMap<FName,FString> & DataLayersDumpString)
```

AST с фрагментами · строки 176–201

```
178 Объявляет — auto GetDataLayerString = [&DataLayersDumpString](const TArray<FName>& DataLayerNames) { if (DataLayerNames.IsEmpty()) { return FString("None"); } return FString::JoinBy(DataLayerNames, TEXT(", "), [&DataLayersDumpString](const FName& DataLayerName) { if (const FString* DumpString = DataLayersDumpString.Find(DataLayerName)) { return *DumpString; } return DataLayerName.ToString(); }); };
195 Вызывает check(ActorDescInstance)
196 Возвращает FString::Printf( TEXT("%s DataLayerNames:%s") LINE_TERMINATOR, *ActorDescInstance->ToString(FWorldPartitionActorDesc::EToStringMode::Verbose), *GetDataLayerString(ActorDescInstance->GetDataLayerInstanceNames().ToArray()) )
```

<a id="sym-1362849"></a>

## GetActorDescDumpString::__anona0e558cb0202

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 179 · function

```
GetActorDescDumpString::__anona0e558cb0202(const TArray<FName>& DataLayerNames)
```

Лямбда AST · строки 179–193

```
178 Захват лямбды — [&DataLayersDumpString]
180 Если (DataLayerNames.IsEmpty())
182   Возвращает FString("None")
185 Возвращает FString::JoinBy(DataLayerNames, TEXT(", "), [&DataLayersDumpString](const FName& DataLayerName) { if (const FString* DumpString = DataLayersDumpString.Find(DataLayerName)) { return *DumpString; } return DataLayerName.ToString(); })
```

<a id="sym-1362850"></a>

## GetActorDescDumpString::__anona0e558cb0202::__anona0e558cb0302

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 186 · function

```
GetActorDescDumpString::__anona0e558cb0202::__anona0e558cb0302(const FName& DataLayerName)
```

Лямбда AST · строки 186–192

```
185 Захват лямбды — [&DataLayersDumpString]
187 Если (const FString* DumpString = DataLayersDumpString.Find(DataLayerName))
189   Возвращает *DumpString
191 Возвращает DataLayerName.ToString()
```

<a id="sym-1362851"></a>

## __anona0e558cb0402

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 207 · function

```
__anona0e558cb0402(const TArray<FString>& Args)
```

Лямбда AST · строки 207–244

```
206 Захват лямбды — []
208 Объявляет — TArray<FString> ActorPaths;
209 Если (Args.Num() > 0)
211   Вызывает ActorPaths.Add(Args[0])
213 Иначе
215   Цикл — for (FSelectionIterator SelectionIt(*GEditor->GetSelectedActors()); SelectionIt; ++SelectionIt)
217     Если (const AActor* Actor = CastChecked<AActor>(*SelectionIt))
219       Вызывает ActorPaths.Add(Actor->GetPathName())
224 Если (!ActorPaths.IsEmpty())
226   Если (UWorld* World = GEditor->GetEditorWorldContext().World())
228     Если (!World->IsGameWorld())
230       Если (UWorldPartition* WorldPartition = World->GetWorldPartition())
232         Объявляет — TMap<FName, FString> DataLayersDumpString = GetDataLayersDumpString(WorldPartition);
233         Перебор — for (const FString& ActorPath : ActorPaths)
235           Если (const FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstanceByPath(ActorPath))
237             Вызывает UE_LOGF(LogWorldPartition, Log, "%ls", *GetActorDescDumpString(ActorDescInstance, DataLayersDumpString))
```

<a id="sym-1362852"></a>

## __anona0e558cb0502

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 251 · function

```
__anona0e558cb0502(const TArray<FString>& Args)
```

Лямбда AST · строки 251–265

```
250 Захват лямбды — []
252 Если (Args.Num() > 0)
254   Если (UWorld* World = GEditor->GetEditorWorldContext().World())
256     Если (!World->IsGameWorld())
258       Если (UWorldPartition* WorldPartition = World->GetWorldPartition())
260         Вызывает WorldPartition->DumpActorDescs(Args[0])
```

<a id="sym-1362853"></a>

## FLoaderAdapterAlwaysLoadedActors::FLoaderAdapterAlwaysLoadedActors

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 271 · function

```
FLoaderAdapterAlwaysLoadedActors::FLoaderAdapterAlwaysLoadedActors(UWorld * InWorld)
```

AST · строки 271–276

```
272 Инициализирует — : FLoaderAdapterShape(InWorld, FBox(FVector(-HALF_WORLD_MAX, -HALF_WORLD_MAX, -HALF_WORLD_MAX), FVector(HALF_WORLD_MAX, HALF_WORLD_MAX, HALF_WORLD_MAX)), TEXT("Always Loaded"))
274 Записывает в bIncludeSpatiallyLoadedActors значение false
275 Записывает в bIncludeNonSpatiallyLoadedActors значение true
```

<a id="sym-1362854"></a>

## FLoaderAdapterAlwaysLoadedActors::RefreshLoadedState

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 278 · function

```
void FLoaderAdapterAlwaysLoadedActors::RefreshLoadedState()
```

Передаёт управление FLoaderAdapterShape::RefreshLoadedState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает FLoaderAdapterShape::RefreshLoadedState()
```

<a id="sym-1362855"></a>

## UWorldPartition::FDisableNonDirtyActorTrackingScope::FDisableNonDirtyActorTrackingScope

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 284 · function

```
UWorldPartition::FDisableNonDirtyActorTrackingScope::FDisableNonDirtyActorTrackingScope(UWorldPartition * InWorldPartition,bool bInDisableTracking)
```

Границы Ctags · строки 284–292

```
287 Если (WorldPartition && WorldPartition->ExternalDirtyActorsTracker)
289   Записывает в bPreviousValue значение WorldPartition->ExternalDirtyActorsTracker->IsNonDirtyTrackingDisabled()
290   Вызывает WorldPartition->ExternalDirtyActorsTracker->SetNonDirtyTrackingDisabled(bInDisableTracking)
```

<a id="sym-1362856"></a>

## UWorldPartition::FDisableNonDirtyActorTrackingScope::~FDisableNonDirtyActorTrackingScope

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 294 · function

```
UWorldPartition::FDisableNonDirtyActorTrackingScope::~FDisableNonDirtyActorTrackingScope()
```

Границы Ctags · строки 294–300

```
296 Если (WorldPartition && WorldPartition->ExternalDirtyActorsTracker)
298   Вызывает WorldPartition->ExternalDirtyActorsTracker->SetNonDirtyTrackingDisabled(bPreviousValue)
```

<a id="sym-1362857"></a>

## UWorldPartition::FWorldPartitionExternalDirtyActorsTracker::FWorldPartitionExternalDirtyActorsTracker

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 302 · function

```
UWorldPartition::FWorldPartitionExternalDirtyActorsTracker::FWorldPartitionExternalDirtyActorsTracker()
```

Границы Ctags · строки 302–304

```
304 Пустое тело функции.
```

<a id="sym-1362858"></a>

## UWorldPartition::FWorldPartitionExternalDirtyActorsTracker::FWorldPartitionExternalDirtyActorsTracker

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 306 · function

```
UWorldPartition::FWorldPartitionExternalDirtyActorsTracker::FWorldPartitionExternalDirtyActorsTracker(UWorldPartition * InWorldPartition)
```

Границы Ctags · строки 306–308

```
308 Пустое тело функции.
```

<a id="sym-1362859"></a>

## UWorldPartition::FWorldPartitionExternalDirtyActorsTracker::OnRemoveNonDirtyActor

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 310 · function

```
void UWorldPartition::FWorldPartitionExternalDirtyActorsTracker::OnRemoveNonDirtyActor(TWeakObjectPtr<AActor> InActor,FWorldPartitionReference & InValue)
```

Границы Ctags · строки 310–327

```
312 Вызывает check(InActor.IsValid())
314 Объявляет — FWorldPartitionReference NonDirtyReference = InValue;
317 Если (!NonDirtyReference.IsValid() && InActor.IsValid())
319   Записывает в NonDirtyReference значение FWorldPartitionReference(Owner, InActor->GetActorGuid())
323 Если (!bIsNonDirtyTrackingDisabled)
325   Вызывает NonDirtyActors.Emplace({ InActor, NonDirtyReference })
```

<a id="sym-1362860"></a>

## UWorldPartition::FWorldPartitionExternalDirtyActorsTracker::Tick

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 329 · function

```
void UWorldPartition::FWorldPartitionExternalDirtyActorsTracker::Tick(float InDeltaSeconds)
```

Границы Ctags · строки 329–349

```
331 Вызывает Super::Tick(InDeltaSeconds)
333 Перебор — for (auto& [Actor, Reference] : NonDirtyActors)
336   Если (DirtyActors.Contains(Actor))
338     Переходит к следующей итерации — continue;
342   Если (Reference.IsValid() && Reference->GetHardRefCount() <= 1 && Owner->PinnedActors && FLoaderAdapterPinnedActors::SupportsPinning(*Reference))
344     Вызывает Owner->PinnedActors->AddActors({ Reference.ToHandle() })
348 Вызывает NonDirtyActors.Empty()
```

<a id="sym-1362861"></a>

## __anona0e558cb0602

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 362 · function

```
__anona0e558cb0602(const TArray<FString>& Args)
```

Лямбда AST · строки 362–374

```
361 Захват лямбды — []
363 Если (Args.Num() == 1)
365   Если (Args[0].Contains(TEXT("Verbose")))
367     Вызывает LogWorldPartition.SetVerbosity(ELogVerbosity::Verbose)
369   Иначе
371     Вызывает LogWorldPartition.SetVerbosity(LogWorldPartition.GetCompileTimeVerbosity())
```

<a id="sym-1362862"></a>

## UWorldPartition::UWorldPartition

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 378 · function

```
UWorldPartition::UWorldPartition(const FObjectInitializer & ObjectInitializer)
```

AST · строки 378–438

```
379 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITOR , EditorHash(nullptr) , AlwaysLoadedActors(nullptr) , ForceLoadedActors(nullptr) , PinnedActors(nullptr) , WorldPartitionEditor(nullptr) , bStreamingWasEnabled(true) , bShouldCheckEnableStreamingWarning(false) , bForceRefreshAlwaysLoaded(false) , bForceRefreshEditor(false) , bEnablingStreamingJustified(false) , bIsPIE(false) , NumUserCreatedLoadedRegions(0) #endif , InitState(EWorldPartitionInitState::Uninitialized) , bStreamingInEnabled(true) , DataLayerManager(nullptr) , StreamingPolicy(nullptr) , Replay(nullptr)
400 Записывает в bEnableStreaming значение true
401 Записывает в bDisableContentBundles значение false
402 Записывает в ServerStreamingMode значение EWorldPartitionServerStreamingMode::ProjectDefault
403 Записывает в ServerStreamingOutMode значение EWorldPartitionServerStreamingOutMode::ProjectDefault
404 Записывает в DataLayersLogicOperator значение EWorldPartitionDataLayersLogicOperator::Or
405 Записывает в StreamingStateEpoch значение 0
407 Записывает в bHasStandaloneHLOD значение false
408 Записывает в bIsStandaloneHLODWorld значение false
409 Записывает в bExternalizeHLODAssets значение false
411 Ветка препроцессора — #if WITH_EDITOR
412   Записывает в bAllowShowingHLODsInEditor значение true
413   Записывает в WorldPartitionStreamingPolicyClass значение UWorldPartitionLevelStreamingPolicy::StaticClass()
415   Если (HasAnyFlags(RF_ClassDefaultObject) && !HasAnyFlags(RF_ImmutableDefaultObject) && IsRunningCookCommandlet())
417     Вызывает FWorldCookPackageSplitter::RegisterCookPackageSubSplitterFactory( GetClass(), { .ShouldSplit = [](TNotNull<const UWorld*> World) -> bool { return World->IsPartitionedWorld(); }, .MakeInstance = [](TNotNull<const UWorld*> World) -> FWorldCookPackageSplitter::ISubSplitter* { return new FWorldPartitionCookPackageSplitter(); }, .ReleaseInstance = [](TNotNull<const UWorld*> World, TNotNull<FWorldCookPackageSplitter::ISubSplitter*> CookPackageSplitter) { delete NotNullGet(CookPackageSplitter); } })
```

<a id="sym-1362863"></a>

## UWorldPartition::UWorldPartition::__anona0e558cb0702

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 422 · function

```
bool UWorldPartition::UWorldPartition::__anona0e558cb0702(TNotNull<const UWorld*> World)
```

Лямбда AST · строки 422–424

```
421 Захват лямбды — []
423 Возвращает World->IsPartitionedWorld()
```

<a id="sym-1362864"></a>

## UWorldPartition::UWorldPartition::__anona0e558cb0802

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 427 · function

```
FWorldCookPackageSplitter::ISubSplitter * UWorldPartition::UWorldPartition::__anona0e558cb0802(TNotNull<const UWorld*> World)
```

Лямбда AST · строки 427–429

```
426 Захват лямбды — []
428 Возвращает new FWorldPartitionCookPackageSplitter()
```

<a id="sym-1362865"></a>

## UWorldPartition::UWorldPartition::__anona0e558cb0902

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 432 · function

```
UWorldPartition::UWorldPartition::__anona0e558cb0902(TNotNull<const UWorld*> World, TNotNull<FWorldCookPackageSplitter::ISubSplitter*> CookPackageSplitter)
```

Лямбда AST · строки 432–434

```
431 Захват лямбды — []
433 Операция — delete NotNullGet(CookPackageSplitter)
```

<a id="sym-1362866"></a>

## UWorldPartition::IsValidPackageName

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 443 · function

```
bool UWorldPartition::IsValidPackageName(const FString & InPackageName)
```

AST · строки 443–453

```
445 Если (FPackageName::IsMemoryPackage(InPackageName))
448   Объявляет — FString PackageName = UWorld::RemovePIEPrefix(InPackageName);
450   Возвращает GeneratedLevelStreamingPackageNames.Contains(PackageName)
452 Возвращает false
```

<a id="sym-1362867"></a>

## UWorldPartition::OnPreBeginPIE

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 455 · function

```
void UWorldPartition::OnPreBeginPIE(bool bStartSimulate)
```

Передаёт управление PrepareEditorGameWorld без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 455–458

```
457 Вызывает PrepareEditorGameWorld()
```

<a id="sym-1362868"></a>

## UWorldPartition::OnPrePIEEnded

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 460 · function

```
void UWorldPartition::OnPrePIEEnded(bool bWasSimulatingInEditor)
```

Передаёт управление ShutdownEditorGameWorld без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 460–463

```
462 Вызывает ShutdownEditorGameWorld()
```

<a id="sym-1362869"></a>

## UWorldPartition::OnCancelPIE

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 465 · function

```
void UWorldPartition::OnCancelPIE()
```

Передаёт управление ShutdownEditorGameWorld без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 465–469

```
468 Вызывает ShutdownEditorGameWorld()
```

<a id="sym-1362870"></a>

## UWorldPartition::PrepareEditorGameWorld

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 471 · function

```
void UWorldPartition::PrepareEditorGameWorld()
```

AST · строки 471–506

```
473 Вызывает check(!bIsPIE)
474 Записывает в bIsPIE значение GIsEditor && !IsRunningGame()
476 Если (bIsPIE)
478   Вызывает OnPrepareEditorGameWorldForPIE.Broadcast(this)
482 Объявляет — FStreamingGenerationMapCheckErrorHandler MapCheckErrorHandler;
483 Объявляет — FStreamingGenerationLogErrorHandler LogErrorHandler;
485 Объявляет — FGenerateStreamingParams Params = FGenerateStreamingParams() .SetErrorHandler(bIsPIE ? (IStreamingGenerationErrorHandler*)&MapCheckErrorHandler : (IStreamingGenerationErrorHandler*)&LogErrorHandler);
488 Объявляет — TArray<FString> OutGeneratedLevelStreamingPackageNames;
489 Объявляет — FGenerateStreamingContext Context = FGenerateStreamingContext() .SetLevelPackagesToGenerate((bIsPIE || IsRunningGame()) ? &OutGeneratedLevelStreamingPackageNames : nullptr);
492 Вызывает GenerateStreaming(Params, Context)
495 Вызывает check(GeneratedLevelStreamingPackageNames.IsEmpty())
496 Перебор — for (const FString& PackageName : OutGeneratedLevelStreamingPackageNames)
499   Объявляет — FString Package = FPaths::RemoveDuplicateSlashes(FPackageName::IsMemoryPackage(PackageName) ? PackageName : TEXT("/Memory/") + PackageName);
500   Вызывает GeneratedLevelStreamingPackageNames.Add(Package)
503 Вызывает RuntimeHash->PrepareEditorGameWorld()
505 Вызывает ExternalDataLayerManager->PrepareEditorGameWorld()
```

<a id="sym-1362871"></a>

## UWorldPartition::ShutdownEditorGameWorld

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 508 · function

```
void UWorldPartition::ShutdownEditorGameWorld()
```

AST · строки 508–521

```
511 Если (bIsPIE)
515   Вызывает RuntimeHash->ShutdownEditorGameWorld()
516   Вызывает FlushStreaming()
517   Вызывает ExternalDataLayerManager->ShutdownEditorGameWorld()
518   Вызывает OnShutdownEditorGameWorldForPIE.Broadcast(this)
519   Записывает в bIsPIE значение false
```

<a id="sym-1362872"></a>

## UWorldPartition::CanEditChange

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 523 · function

```
bool UWorldPartition::CanEditChange(const FProperty * InProperty) const
```

AST · строки 523–540

```
525 Если (!Super::CanEditChange(InProperty))
527   Возвращает false
530 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UWorldPartition, ServerStreamingOutMode))
532   Возвращает bEnableStreaming && (ServerStreamingMode != EWorldPartitionServerStreamingMode::Disabled)
534 Иначе
534   Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UWorldPartition, ServerStreamingMode))
536     Возвращает bEnableStreaming
539 Возвращает true
```

<a id="sym-1362873"></a>

## UWorldPartition::PostEditChangeChainProperty

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 542 · function

```
void UWorldPartition::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 542–575

```
544 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
546 Объявляет — static FName NAME_RuntimeCellsTransformerStack("RuntimeCellsTransformerStack");
547 Объявляет — FName PropertyName = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None;
549 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FRuntimeCellTransformerInstance, Class))
551   Объявляет — int32 TransformerIndex = PropertyChangedEvent.GetArrayIndex(NAME_RuntimeCellsTransformerStack.ToString());
552   Вызывает check(RuntimeCellsTransformerStack.IsValidIndex(TransformerIndex))
554   Объявляет — FRuntimeCellTransformerInstance& TransformerInstance = RuntimeCellsTransformerStack[TransformerIndex];
556   Объявляет — UWorldPartitionRuntimeCellTransformer* OldTransformerInstance = TransformerInstance.Instance;
558   Записывает в TransformerInstance.Instance значение TransformerInstance.Class ? NewObject<UWorldPartitionRuntimeCellTransformer>(this, TransformerInstance.Class, NAME_None, RF_Transactional) : nullptr
560   Если (OldTransformerInstance && TransformerInstance.Instance)
562     Объявляет — UEngine::FCopyPropertiesForUnrelatedObjectsParams Params;
563     Вызывает UEngine::CopyPropertiesForUnrelatedObjects(OldTransformerInstance, TransformerInstance.Instance, Params)
568 Если (!EditorHash)
570   Если (UWorld* OuterWorld = GetWorld())
572     Вызывает CreateOrRepairWorldPartition(OuterWorld->GetWorldSettings())
```

<a id="sym-1362874"></a>

## UWorldPartition::PostDuplicate

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 577 · function

```
void UWorldPartition::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 577–656

```
579 Вызывает Super::PostDuplicate(DuplicateMode)
581 Если (DuplicateMode == EDuplicateMode::PIE)
583   Вызывает UE_SCOPED_TIMER(TEXT("UWorldPartition::PostDuplicatePIE"), LogWorldPartition, Display)
584   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartition::PostDuplicatePIE)
588   Операция — class FArchiveClearEditorOnlyActorReferences : public FArchiveUObject { public: FArchiveClearEditorOnlyActorReferences(AActor* InRoot) : Root(InRoot) { ArIgnoreOuterRef = true; ArIsObjectReferenceCollector = true; ArIsModifyingWeakAndStrongReferences = true; ArShouldSkipBulkData = true; SetIsPersistent(true); SetShouldSkipCompilingAssets(true); SetIsSaving(true); Root->Serialize(*this); } virtual FArchive& operator<<(UObject*& InObj) override { if (InObj && (InObj != Root) && !InObj->IsTemplate()) { if (AActor* Actor = Cast<AActor>(InObj)) { if (Actor->IsEditorOnly() && !Actor->IsEditorOnlyLoadedInPIE()) { InObj = nullptr; UE_LOGF(LogWorldPartition, Log, "Cleared actor editor-only reference '%ls' -> '%ls'.", *Root->GetActorNameOrLabel(), *Actor->GetActorNameOrLabel()); } } else if (InObj->IsInOuter(Root) && !InObj->IsA<UWorldPartition>()) { bool bWasAlreadyInSet; SubObjects.Add(InObj, &bWasAlreadyInSet); if (!bWasAlreadyInSet) { InObj->Serialize(*this); } } } return *this; } virtual FArchive& operator<<(FWeakObjectPtr& Value) override { if (UObject* Object = Value.Get()) { *this << Object; Value = Object; } return *this; } private: AActor* Root; TSet<UObject*> SubObjects; }
648   Перебор — for (AActor* Actor : GetWorld()->PersistentLevel->Actors)
650     Если (Actor)
652       Объявляет — FArchiveClearEditorOnlyActorReferences ClearEditorOnlyActorReferencesAr(Actor);
```

<a id="sym-1362875"></a>

## UWorldPartition::PostDuplicate::FArchiveClearEditorOnlyActorReferences::FArchiveClearEditorOnlyActorReferences

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 591 · function

```
UWorldPartition::PostDuplicate::FArchiveClearEditorOnlyActorReferences::FArchiveClearEditorOnlyActorReferences(AActor * InRoot)
```

AST · строки 591–604

```
592 Инициализирует — : Root(InRoot)
594 Записывает в ArIgnoreOuterRef значение true
595 Записывает в ArIsObjectReferenceCollector значение true
596 Записывает в ArIsModifyingWeakAndStrongReferences значение true
597 Записывает в ArShouldSkipBulkData значение true
599 Вызывает SetIsPersistent(true)
600 Вызывает SetShouldSkipCompilingAssets(true)
601 Вызывает SetIsSaving(true)
603 Вызывает Root->Serialize(*this)
```

<a id="sym-1362876"></a>

## UWorldPartition::PostDuplicate::FArchiveClearEditorOnlyActorReferences::operator <<

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 606 · function

```
FArchive & UWorldPartition::PostDuplicate::FArchiveClearEditorOnlyActorReferences::operator <<(UObject * & InObj)
```

Границы Ctags · строки 606–631

```
608 Если (InObj && (InObj != Root) && !InObj->IsTemplate())
610   Если (AActor* Actor = Cast<AActor>(InObj))
612     Если (Actor->IsEditorOnly() && !Actor->IsEditorOnlyLoadedInPIE())
614       Записывает в InObj значение nullptr
615       Вызывает UE_LOGF(LogWorldPartition, Log, "Cleared actor editor-only reference '%ls' -> '%ls'.", *Root->GetActorNameOrLabel(), *Actor->GetActorNameOrLabel())
618   Иначе
618     Если (InObj->IsInOuter(Root) && !InObj->IsA<UWorldPartition>())
620       Объявляет — bool bWasAlreadyInSet;
621       Вызывает SubObjects.Add(InObj, &bWasAlreadyInSet)
623       Если (!bWasAlreadyInSet)
625         Вызывает InObj->Serialize(*this)
630 Возвращает *this
```

<a id="sym-1362877"></a>

## UWorldPartition::PostDuplicate::FArchiveClearEditorOnlyActorReferences::operator <<

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 633 · function

```
FArchive & UWorldPartition::PostDuplicate::FArchiveClearEditorOnlyActorReferences::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 633–641

```
635 Если (UObject* Object = Value.Get())
637   Операция — *this << Object
638   Записывает в Value значение Object
640 Возвращает *this
```

<a id="sym-1362878"></a>

## UWorldPartition::OnCookEvent

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 658 · function

```
void UWorldPartition::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & CookContext)
```

AST · строки 658–666

```
660 Вызывает Super::OnCookEvent(CookEvent, CookContext)
661 Если (CookEvent == UE::Cook::ECookEvent::PlatformCookDependencies && CookContext.IsCooking())
663   Объявляет — FARFilter Filter = FExternalObjectAndActorDependencyGatherer::GetQueryFilter(GetPackage()->GetFName());
664   Вызывает CookContext.AddLoadBuildDependency(UE::Cook::FCookDependency::AssetRegistryQuery(MoveTemp(Filter)))
```

<a id="sym-1362879"></a>

## UWorldPartition::PreSave

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 668 · function

```
void UWorldPartition::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 668–676

```
670 Вызывает Super::PreSave(SaveContext)
673 Объявляет — const ActorsReferencesUtils::FGetActorReferencesParams Params = ActorsReferencesUtils::FGetActorReferencesParams(GetWorld()) .SetRequiredFlags(RF_HasExternalPackage);
675 Записывает в WorldExternalActorReferences значение ActorsReferencesUtils::GetActorReferences(Params)
```

<a id="sym-1362880"></a>

## UWorldPartition::GetWorldPartitionEditorName

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 678 · function

```
FName UWorldPartition::GetWorldPartitionEditorName() const
```

AST · строки 678–685

```
680 Если (SupportsStreaming())
682   Возвращает EditorHash->GetWorldPartitionEditorName()
684 Возвращает NAME_None
```

<a id="sym-1362881"></a>

## UWorldPartition::CanInitialize

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 688 · function

```
bool UWorldPartition::CanInitialize(UWorld * InWorld) const
```

AST · строки 688–702

```
690 Вызывает check(InWorld)
691 Если (!IsInitialized() && InWorld->IsGameWorld())
693   Если (UWorldPartitionSubsystem* WorldPartitionSubsystem = InWorld->GetSubsystem<UWorldPartitionSubsystem>())
695     Если (WorldPartitionSubsystem->HasUninitializationPendingStreamingLevels(this))
697       Возвращает false
701 Возвращает true
```

<a id="sym-1362882"></a>

## UWorldPartition::Initialize

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 704 · function

```
void UWorldPartition::Initialize(UWorld * InWorld,const FTransform & InTransform)
```

AST · строки 704–909

```
706 Вызывает UE_SCOPED_TIMER(TEXT("WorldPartition initialize"), LogWorldPartition, Display)
707 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartition::Initialize)
709 Вызывает check(!World || (World == InWorld))
710 Если (!ensure(!IsInitialized()))
712   Завершает вызов без значения
715 Если (IsTemplate())
717   Завершает вызов без значения
720 Вызывает check(InWorld)
721 Вызывает check(CanInitialize(InWorld))
722 Записывает в World значение InWorld
724 Если (!InTransform.Equals(FTransform::Identity))
726   Записывает в InstanceTransform значение InTransform
729 Вызывает check(InitState == EWorldPartitionInitState::Uninitialized)
730 Записывает в InitState значение EWorldPartitionInitState::Initializing
732 Объявляет — UWorld* OuterWorld = GetTypedOuter<UWorld>();
733 Вызывает check(OuterWorld)
735 Вызывает RegisterDelegates()
737 Если (IsMainWorldPartition())
739   Вызывает AWorldPartitionReplay::Initialize(World)
742 Объявляет — const bool bIsGame = IsRunningGame();
743 Объявляет — const bool bIsEditor = !World->IsGameWorld();
744 Объявляет — const bool bIsCooking = IsRunningCookCommandlet();
745 Объявляет — const bool bIsPIEWorldTravel = (World->WorldType == EWorldType::PIE) && !StreamingPolicy;
746 Объявляет — const bool bIsDedicatedServer = IsRunningDedicatedServer();
748 Ветка препроцессора — #if !UE_BUILD_TEST && !UE_BUILD_SHIPPING
749   Вызывает UE_LOGF(LogWorldPartition, Log, "UWorldPartition::Initialize : World = %ls, World Type = %ls, IsMainWorldPartition = %d, Location = %ls, Rotation = %ls, IsEditor = %d, IsGame = %d, IsPIEWorldTravel = %d, IsCooking = %d", *OuterWorld->GetPathName(), LexToString(World->WorldType), IsMainWorldPartition() ? 1 : 0, *InTransform.GetLocation().ToCompactString(), *InTransform.Rotator().ToCompactString(), bIsEditor, bIsGame, bIsPIEWorldTravel, bIsCooking)
760   Если (World->IsGameWorld())
762     Вызывает UE_LOGF(LogWorldPartition, Log, "UWorldPartition::Initialize Context : World NetMode = %ls, IsServer = %d, IsDedicatedServer = %d, IsServerStreamingEnabled = %d, IsServerStreamingOutEnabled = %d, IsUsingMakingVisibleTransaction = %d, IsUsingMakingInvisibleTransaction = %d", *ToString(World->GetNetMode()), IsServer() ? 1 : 0, bIsDedicatedServer ? 1 : 0, IsServerStreamingEnabled() ? 1 : 0, IsServerStreamingOutEnabled() ? 1 : 0, UseMakingVisibleTransactionRequests() ? 1 : 0, UseMakingInvisibleTransactionRequests() ? 1 : 0)
773 Объявляет — auto CreateAndInitializeDataLayerManager = [this]() { check(!DataLayerManager); DataLayerManager = NewObject<UDataLayerManager>(this, TEXT("DataLayerManager"), RF_Transient); DataLayerManager->Initialize(); };
780 Ветка препроцессора — #if WITH_EDITOR
781   Если (bEnableStreaming)
783     Записывает в bStreamingWasEnabled значение true
786   Если (bIsGame || bIsCooking)
789     Записывает в EditorHash значение nullptr
790     Записывает в AlwaysLoadedActors значение nullptr
792   Иначе
792     Если (bIsEditor)
794       Вызывает CreateOrRepairWorldPartition(OuterWorld->GetWorldSettings())
796       Вызывает check(!StreamingPolicy)
797       Вызывает check(EditorHash)
799       Вызывает EditorHash->Initialize()
801       Записывает в AlwaysLoadedActors значение new FLoaderAdapterAlwaysLoadedActors(OuterWorld)
803       Если (IsMainWorldPartition())
805         Записывает в PinnedActors значение new FLoaderAdapterPinnedActors(OuterWorld)
807         Записывает в ForceLoadedActors значение IWorldPartitionEditorModule::Get().GetEnableLoadingInEditor() ? nullptr : new FLoaderAdapterActorList(OuterWorld)
811   Вызывает check(RuntimeHash)
812   Вызывает RuntimeHash->SetFlags(RF_Transactional)
814   Если (bIsEditor || bIsGame || bIsPIEWorldTravel || bIsDedicatedServer)
816     Объявляет — UActorDescContainerInstance::FInitializeParams ContainerInitParams(UActorDescContainerInstance::GetContainerPackageNameFromWorld(OuterWorld));
817     Вызывает ContainerInitParams.SetShouldRegisterEditorDeletages(bIsEditor)
818     Записывает в ContainerInitParams.bShouldGatherInternalActors значение false
820     Записывает в ActorDescContainerInstance значение RegisterActorDescContainerInstance(ContainerInitParams)
822     Вызывает CreateAndInitializeDataLayerManager()
823     Вызывает InitializeActorDescContainerEditorStreaming(ActorDescContainerInstance)
827 Ветка препроцессора — #if !WITH_EDITOR
828   Вызывает check(!DataLayerManager)
829   Вызывает check(!ExternalDataLayerManager)
833 Если (!DataLayerManager)
835   Вызывает CreateAndInitializeDataLayerManager()
839 Если (!ExternalDataLayerManager)
841   Записывает в ExternalDataLayerManager значение NewObject<UExternalDataLayerManager>(this, TEXT("ExternalDataLayerManager"), RF_Transient | RF_Transactional)
843 Вызывает ExternalDataLayerManager->Initialize()
845 Ветка препроцессора — #if WITH_EDITOR
846   Если (bIsEditor)
849     Если (!GetInstanceTransform().Equals(FTransform::Identity))
851       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApplyLevelTransform)
853       Вызывает check(!OuterWorld->PersistentLevel->bAlreadyMovedActors)
854       Перебор — for (AActor* Actor : OuterWorld->PersistentLevel->Actors)
856         Если (Actor)
858           Объявляет — FLevelUtils::FApplyLevelTransformParams TransformParams(Actor->GetLevel(), GetInstanceTransform());
859           Записывает в TransformParams.Actor значение Actor
860           Записывает в TransformParams.bDoPostEditMove значение true
861           Вызывает FLevelUtils::ApplyLevelTransform(TransformParams)
865       Записывает в OuterWorld->PersistentLevel->bAlreadyMovedActors значение true
869   Если (bIsEditor && !bIsCooking)
872     Если (AlwaysLoadedActors)
874       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LoadAlwaysLoaded)
875       Вызывает AlwaysLoadedActors->Load()
880     Если (IsMainWorldPartition() && IsStreamingEnabled() && !IsRunningCommandlet() && !GIsAutomationTesting)
883       Если (GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->GetEnableLoadingOfLastLoadedRegions())
885         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LoadLastLoadedRegions)
886         Вызывает LoadLastLoadedRegions()
892 Записывает в InitState значение EWorldPartitionInitState::Initialized
894 Ветка препроцессора — #if WITH_EDITOR
895   Если (!bIsEditor)
897     Если (bIsGame || bIsPIEWorldTravel || bIsDedicatedServer)
899       Вызывает PrepareEditorGameWorld()
904     Вызывает FWorldPartitionLevelHelper::RemapLevelSoftObjectPaths(OuterWorld->PersistentLevel, this)
908 Вызывает FWorldPartitionEvents::BroadcastWorldPartitionInitialized(World, this)
```

<a id="sym-1362883"></a>

## UWorldPartition::Initialize::__anona0e558cb0a02

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 774 · function

```
UWorldPartition::Initialize::__anona0e558cb0a02()
```

Лямбда AST · строки 774–778

```
773 Захват лямбды — [this]
775 Вызывает check(!DataLayerManager)
776 Записывает в DataLayerManager значение NewObject<UDataLayerManager>(this, TEXT("DataLayerManager"), RF_Transient)
777 Вызывает DataLayerManager->Initialize()
```

<a id="sym-1362884"></a>

## UWorldPartition::OnCleanupLevel

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 911 · function

```
void UWorldPartition::OnCleanupLevel()
```

AST · строки 911–918

```
913 Ветка препроцессора — #if WITH_EDITOR
914   Объявляет — FWorldPartitionLoadingContext::FNull LoadingContext;
917 Вызывает Uninitialize()
```

<a id="sym-1362885"></a>

## UWorldPartition::Uninitialize

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 920 · function

```
void UWorldPartition::Uninitialize()
```

AST · строки 920–1012

```
922 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartition::Uninitialize)
924 Если (IsInitialized())
926   Вызывает check(World)
928   Вызывает UE_LOGF(LogWorldPartition, Log, "UWorldPartition::Uninitialize : World = %ls", *GetTypedOuter<UWorld>()->GetPathName())
930   Записывает в InitState значение EWorldPartitionInitState::Uninitializing
932   Если (IsMainWorldPartition())
934     Вызывает AWorldPartitionReplay::Uninitialize(World)
937   Вызывает UnregisterDelegates()
940   Если (World->IsGameWorld())
942     Вызывает UWorldPartitionSubsystem::UpdateStreamingStateInternal(World, this)
945   Ветка препроцессора — #if WITH_EDITOR
946     Если (IsMainWorldPartition())
948       Вызывает SavePerUserSettings()
951     Если (World->IsGameWorld())
953       Вызывает ShutdownEditorGameWorld()
956     Если (AlwaysLoadedActors)
958       Операция — delete AlwaysLoadedActors
959       Записывает в AlwaysLoadedActors значение nullptr
962     Если (PinnedActors)
964       Операция — delete PinnedActors
965       Записывает в PinnedActors значение nullptr
968     Если (ForceLoadedActors)
970       Операция — delete ForceLoadedActors
971       Записывает в ForceLoadedActors значение nullptr
974     Если (RegisteredEditorLoaderAdapters.Num())
976       Перебор — for (UWorldPartitionEditorLoaderAdapter* RegisteredEditorLoaderAdapter : RegisteredEditorLoaderAdapters)
978         Вызывает RegisteredEditorLoaderAdapter->Release()
981       Вызывает RegisteredEditorLoaderAdapters.Empty()
986   Если (ExternalDataLayerManager)
988     Вызывает ExternalDataLayerManager->DeInitialize()
989     Записывает в ExternalDataLayerManager значение nullptr
992   Если (DataLayerManager)
994     Вызывает DataLayerManager->DeInitialize()
995     Записывает в DataLayerManager значение nullptr
998   Ветка препроцессора — #if WITH_EDITOR
999     Вызывает UninitializeActorDescContainers()
1000     Записывает в ActorDescContainerInstance значение nullptr
1002     Записывает в EditorHash значение nullptr
1003     Записывает в bIsPIE значение false
1006   Записывает в InitState значение EWorldPartitionInitState::Uninitialized
1008   Вызывает FWorldPartitionEvents::BroadcastWorldPartitionUninitialized(World, this)
1010   Записывает в World значение nullptr
```

<a id="sym-1362886"></a>

## UWorldPartition::GetDataLayerManager

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1014 · function

```
UDataLayerManager * UWorldPartition::GetDataLayerManager() const
```

AST · строки 1014–1017

```
1016 Возвращает DataLayerManager
```

<a id="sym-1362887"></a>

## UWorldPartition::GetResolvingDataLayerManager

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1019 · function

```
UDataLayerManager * UWorldPartition::GetResolvingDataLayerManager() const
```

AST · строки 1019–1029

```
1021 Если (UWorld* OwningWorld = GetWorld(); OwningWorld && !OwningWorld->IsGameWorld())
1023   Если (UWorldPartition* OwningWorldPartition = OwningWorld->GetWorldPartition())
1025     Возвращает UDataLayerManager::GetDataLayerManager(OwningWorldPartition)
1028 Возвращает GetDataLayerManager()
```

<a id="sym-1362888"></a>

## UWorldPartition::GetExternalDataLayerManager

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1031 · function

```
UExternalDataLayerManager * UWorldPartition::GetExternalDataLayerManager() const
```

AST · строки 1031–1034

```
1033 Возвращает ExternalDataLayerManager
```

<a id="sym-1362889"></a>

## UWorldPartition::IsInitialized

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1036 · function

```
bool UWorldPartition::IsInitialized() const
```

Результат определяет оператор == для левого операнда InitState и правого операнда EWorldPartitionInitState::Initialized.

AST · строки 1036–1039

```
1038 Возвращает InitState == EWorldPartitionInitState::Initialized
```

<a id="sym-1362890"></a>

## UWorldPartition::SupportsStreaming

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1041 · function

```
bool UWorldPartition::SupportsStreaming() const
```

AST · строки 1041–1044

```
1043 Возвращает World ? World->GetWorldSettings()->SupportsWorldPartitionStreaming() : false
```

<a id="sym-1362891"></a>

## UWorldPartition::IsStreamingEnabled

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1046 · function

```
bool UWorldPartition::IsStreamingEnabled() const
```

AST · строки 1046–1049

```
1048 Возвращает bEnableStreaming && SupportsStreaming()
```

<a id="sym-1362892"></a>

## UWorldPartition::CanStream

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1051 · function

```
bool UWorldPartition::CanStream() const
```

AST · строки 1051–1073

```
1053 Если (!IsInitialized())
1055   Возвращает false
1058 Объявляет — const ULevel* PersistentLevel = GetTypedOuter<UWorld>()->PersistentLevel;
1061 Если (!PersistentLevel->GetWorld() || PersistentLevel->GetWorld()->GetShouldForceUnloadStreamingLevels())
1063   Возвращает false
1067 Если (ULevelStreaming* LevelStreaming = ULevelStreaming::FindStreamingLevel(PersistentLevel))
1069   Возвращает !LevelStreaming->GetIsRequestingUnloadAndRemoval() && LevelStreaming->ShouldBeVisible()
1072 Возвращает true
```

<a id="sym-1362893"></a>

## UWorldPartition::IsMainWorldPartition

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1075 · function

```
bool UWorldPartition::IsMainWorldPartition() const
```

AST · строки 1075–1079

```
1077 Вызывает check(World)
1078 Возвращает World == GetTypedOuter<UWorld>()
```

<a id="sym-1362894"></a>

## UWorldPartition::OnLevelActorDeleted

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1082 · function

```
void UWorldPartition::OnLevelActorDeleted(AActor * Actor)
```

AST · строки 1082–1091

```
1084 Если (UE::GetIsEditorLoadingPackage())
1086   Если (UActorDescContainerInstance* DescContainerInstance = GetActorDescContainerInstance())
1088     Вызывает DescContainerInstance->RemoveActor(Actor->GetActorGuid())
```

<a id="sym-1362895"></a>

## UWorldPartition::OnPostBugItGoCalled

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1093 · function

```
void UWorldPartition::OnPostBugItGoCalled(const FVector & Loc,const FRotator & Rot)
```

AST · строки 1093–1111

```
1095 Если (GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->GetBugItGoLoadRegion())
1097   Объявляет — const FVector LoadExtent(UWorldPartition::LoadingRangeBugItGo, UWorldPartition::LoadingRangeBugItGo, HALF_WORLD_MAX);
1098   Объявляет — const FBox LoadCellsBox(Loc - LoadExtent, Loc + LoadExtent);
1100   Если (IWorldPartitionEditorModule::Get().GetEnableLoadingInEditor())
1102     Объявляет — UWorldPartitionEditorLoaderAdapter* EditorLoaderAdapter = CreateEditorLoaderAdapter<FLoaderAdapterShape>(World, LoadCellsBox, TEXT("BugItGo"));
1103     Вызывает EditorLoaderAdapter->GetLoaderAdapter()->Load()
1106   Если (WorldPartitionEditor)
1108     Вызывает WorldPartitionEditor->FocusBox(LoadCellsBox)
```

<a id="sym-1362896"></a>

## UWorldPartition::RegisterDelegates

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1114 · function

```
void UWorldPartition::RegisterDelegates()
```

AST · строки 1114–1156

```
1116 Вызывает check(World)
1118 Ветка препроцессора — #if WITH_EDITOR
1119   Если (GEditor && !IsTemplate() && !World->IsGameWorld() && !IsRunningCookCommandlet())
1121     Если (IsMainWorldPartition())
1123       Вызывает FEditorDelegates::PreBeginPIE.AddUObject(this, &UWorldPartition::OnPreBeginPIE)
1124       Вызывает FEditorDelegates::PrePIEEnded.AddUObject(this, &UWorldPartition::OnPrePIEEnded)
1125       Вызывает FEditorDelegates::CancelPIE.AddUObject(this, &UWorldPartition::OnCancelPIE)
1126       Вызывает FGameDelegates::Get().GetEndPlayMapDelegate().AddUObject(this, &UWorldPartition::ShutdownEditorGameWorld)
1127       Вызывает GEditor->OnLevelActorDeleted().AddUObject(this, &UWorldPartition::OnLevelActorDeleted)
1128       Вызывает GEditor->OnPostBugItGoCalled().AddUObject(this, &UWorldPartition::OnPostBugItGoCalled)
1129       Вызывает GEditor->OnEditorClose().AddUObject(this, &UWorldPartition::SavePerUserSettings)
1130       Вызывает FWorldDelegates::OnPostWorldRename.AddUObject(this, &UWorldPartition::OnWorldRenamed)
1133     Если (!IsRunningCommandlet())
1135       Записывает в ExternalDirtyActorsTracker значение MakeUnique<FWorldPartitionExternalDirtyActorsTracker>(this)
1140 Если (World->IsGameWorld())
1142   Если (IsMainWorldPartition())
1144     Вызывает World->OnWorldPreBeginPlay.AddUObject(this, &UWorldPartition::OnWorldPreBeginPlay)
1145     Вызывает World->OnWorldMatchStarting.AddUObject(this, &UWorldPartition::OnWorldMatchStarting)
1147     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1148       Вызывает FCoreDelegates::OnGetOnScreenMessages.AddUObject(this, &UWorldPartition::GetOnScreenMessages)
1152   Вызывает World->GetSubsystem<UWorldPartitionSubsystem>()->OnStreamingStateUpdated().AddUObject(this, &UWorldPartition::OnStreamingStateUpdated)
1155 Вызывает GetTypedOuter<ULevel>()->OnCleanupLevel.AddUObject(this, &UWorldPartition::OnCleanupLevel)
```

<a id="sym-1362897"></a>

## UWorldPartition::UnregisterDelegates

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1158 · function

```
void UWorldPartition::UnregisterDelegates()
```

AST · строки 1158–1201

```
1160 Вызывает check(World)
1162 Ветка препроцессора — #if WITH_EDITOR
1163   Если (GEditor && !IsTemplate() && !World->IsGameWorld() && !IsRunningCookCommandlet())
1165     Если (IsMainWorldPartition())
1167       Вызывает FWorldDelegates::OnPostWorldRename.RemoveAll(this)
1168       Вызывает FEditorDelegates::PreBeginPIE.RemoveAll(this)
1169       Вызывает FEditorDelegates::PrePIEEnded.RemoveAll(this)
1170       Вызывает FEditorDelegates::CancelPIE.RemoveAll(this)
1171       Вызывает FGameDelegates::Get().GetEndPlayMapDelegate().RemoveAll(this)
1173       Вызывает GEditor->OnLevelActorDeleted().RemoveAll(this)
1174       Вызывает GEditor->OnPostBugItGoCalled().RemoveAll(this)
1175       Вызывает GEditor->OnEditorClose().RemoveAll(this)
1178     Если (!IsRunningCommandlet())
1180       Вызывает ExternalDirtyActorsTracker.Reset()
1185 Если (World->IsGameWorld())
1187   Если (IsMainWorldPartition())
1189     Вызывает World->OnWorldPreBeginPlay.RemoveAll(this)
1190     Вызывает World->OnWorldMatchStarting.RemoveAll(this)
1192     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1193       Вызывает FCoreDelegates::OnGetOnScreenMessages.RemoveAll(this)
1197   Вызывает World->GetSubsystem<UWorldPartitionSubsystem>()->OnStreamingStateUpdated().RemoveAll(this)
1200 Вызывает GetTypedOuter<ULevel>()->OnCleanupLevel.RemoveAll(this)
```

<a id="sym-1362898"></a>

## UWorldPartition::GetOnScreenMessages

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1204 · function

```
void UWorldPartition::GetOnScreenMessages(FCoreDelegates::FSeverityMessageMap & OutMessages)
```

AST · строки 1204–1210

```
1206 Если (StreamingPolicy)
1208   Вызывает StreamingPolicy->GetOnScreenMessages(OutMessages)
```

<a id="sym-1362899"></a>

## UWorldPartition::OnWorldPreBeginPlay

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1213 · function

```
void UWorldPartition::OnWorldPreBeginPlay()
```

AST · строки 1213–1219

```
1215 Вызывает check(GetWorld()->IsGameWorld())
1218 Вызывает GetWorld()->BlockTillLevelStreamingCompleted()
```

<a id="sym-1362900"></a>

## UWorldPartition::OnWorldMatchStarting

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1221 · function

```
void UWorldPartition::OnWorldMatchStarting()
```

AST · строки 1221–1227

```
1223 Вызывает check(GetWorld()->IsGameWorld())
1226 Вызывает GetWorld()->BlockTillLevelStreamingCompleted()
```

<a id="sym-1362901"></a>

## UWorldPartition::OnStreamingStateUpdated

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1229 · function

```
void UWorldPartition::OnStreamingStateUpdated()
```

AST · строки 1229–1236

```
1231 Вызывает check(GetWorld()->IsGameWorld())
1232 Если (StreamingPolicy)
1234   Вызывает StreamingPolicy->OnStreamingStateUpdated()
```

<a id="sym-1362902"></a>

## UWorldPartition::OnPreChangeStreamingContent

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1238 · function

```
void UWorldPartition::OnPreChangeStreamingContent()
```

AST · строки 1238–1244

```
1240 Если (StreamingPolicy)
1242   Вызывает StreamingPolicy->OnPreChangeStreamingContent()
```

<a id="sym-1362903"></a>

## UWorldPartition::GetUpdateStreamingStateEpoch

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1246 · function

```
int32 UWorldPartition::GetUpdateStreamingStateEpoch() const
```

Выбирает возвращаемое выражение по условию StreamingPolicy. При истинном условии вычисляется StreamingPolicy->UpdateStreamingStateCounter, при ложном — 0.

AST · строки 1246–1249

```
1248 Возвращает StreamingPolicy ? StreamingPolicy->UpdateStreamingStateCounter : 0
```

<a id="sym-1362904"></a>

## UWorldPartition::CreateOrRepairWorldPartition

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1252 · function

```
UWorldPartition * UWorldPartition::CreateOrRepairWorldPartition(AWorldSettings * WorldSettings,TSubclassOf<UWorldPartitionEditorHash> EditorHashClass,TSubclassOf<UWorldPartitionRuntimeHash> RuntimeHashClass)
```

AST · строки 1252–1315

```
1254 Объявляет — UWorld* OuterWorld = WorldSettings->GetTypedOuter<UWorld>();
1255 Объявляет — UWorldPartition* WorldPartition = WorldSettings->GetWorldPartition();
1257 Если (!WorldPartition)
1259   Записывает в WorldPartition значение NewObject<UWorldPartition>(WorldSettings, NAME_None, RF_Transactional)
1260   Вызывает WorldSettings->SetWorldPartition(WorldPartition)
1263   Записывает в WorldSettings->bIncludeGridSizeInNameForFoliageActors значение true
1264   Записывает в WorldSettings->bIncludeGridSizeInNameForPartitionedActors значение true
1266   Если (IWorldPartitionEditorModule* WorldPartitionEditorModulePtr = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor"))
1268     Записывает в WorldSettings->InstancedFoliageGridSize значение WorldPartitionEditorModulePtr->GetInstancedFoliageGridSize()
1269     Записывает в WorldSettings->DefaultPlacementGridSize значение WorldPartitionEditorModulePtr->GetPlacementGridSize()
1272   Вызывает WorldSettings->MarkPackageDirty()
1274   Записывает в WorldPartition->DefaultHLODLayer значение UHLODLayer::GetEngineDefaultHLODLayersSetup()
1276   Объявляет — AWorldDataLayers* WorldDataLayers = OuterWorld->GetWorldDataLayers();
1277   Если (!WorldDataLayers)
1279     Записывает в WorldDataLayers значение AWorldDataLayers::Create(OuterWorld)
1280     Вызывает OuterWorld->SetWorldDataLayers(WorldDataLayers)
1283   Вызывает FWorldPartitionMiniMapHelper::GetWorldPartitionMiniMap(OuterWorld, true)
1285   Записывает в WorldPartition->DataLayersLogicOperator значение UWorldPartitionSettings::Get()->GetNewMapsDataLayersLogicOperator()
1288 Если (!WorldPartition->EditorHash)
1290   Если (!EditorHashClass)
1292     Записывает в EditorHashClass значение UWorldPartitionSettings::Get()->GetEditorHashDefaultClass()
1295   Вызывает check(EditorHashClass)
1296   Записывает в WorldPartition->EditorHash значение NewObject<UWorldPartitionEditorHash>(WorldPartition, EditorHashClass)
1297   Вызывает WorldPartition->EditorHash->SetDefaultValues()
1300 Если (!WorldPartition->RuntimeHash)
1302   Если (!RuntimeHashClass)
1304     Записывает в RuntimeHashClass значение UWorldPartitionSettings::Get()->GetRuntimeHashDefaultClass()
1307   Вызывает check(RuntimeHashClass)
1308   Записывает в WorldPartition->RuntimeHash значение NewObject<UWorldPartitionRuntimeHash>(WorldPartition, RuntimeHashClass, NAME_None, RF_Transactional)
1309   Вызывает WorldPartition->RuntimeHash->SetDefaultValues()
1312 Записывает в OuterWorld->PersistentLevel->bIsPartitioned значение true
1314 Возвращает WorldPartition
```

<a id="sym-1362905"></a>

## UWorldPartition::RemoveWorldPartition

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1317 · function

```
bool UWorldPartition::RemoveWorldPartition(AWorldSettings * WorldSettings)
```

AST · строки 1317–1360

```
1319 Если (UWorldPartition* WorldPartition = WorldSettings->GetWorldPartition())
1321   Если (!WorldPartition->IsStreamingEnabled())
1323     Объявляет — ULevel* PersistentLevel = WorldSettings->GetLevel();
1325     Объявляет — TArray<FWorldPartitionReference> ActorReferences;
1326     Вызывает ActorReferences.Reserve(PersistentLevel->Actors.Num())
1328     Вызывает WorldSettings->Modify()
1330     Перебор — for (AActor* Actor : PersistentLevel->Actors)
1332       Если (Actor)
1334         Если (Cast<AWorldDataLayers>(Actor) || Cast<AWorldPartitionMiniMap>(Actor) || Cast<AWorldPartitionHLOD>(Actor))
1336           Вызывает Actor->Destroy()
1338         Иначе
1338           Если (Actor->GetExternalPackage())
1340             Вызывает ActorReferences.Emplace(WorldPartition, Actor->GetActorGuid())
1342             Вызывает WorldPartition->RemoveActor(Actor->GetActorGuid())
1347     Вызывает WorldPartition->Uninitialize()
1348     Вызывает WorldSettings->SetWorldPartition(nullptr)
1349     Записывает в PersistentLevel->bIsPartitioned значение false
1351     Если (WorldPartition->WorldPartitionEditor)
1353       Вызывает WorldPartition->WorldPartitionEditor->Reconstruct()
1356     Возвращает true
1359 Возвращает false
```

<a id="sym-1362906"></a>

## UWorldPartition::GetStreamingSources

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1363 · function

```
const TArray<FWorldPartitionStreamingSource> & UWorldPartition::GetStreamingSources() const
```

Границы Ctags · строки 1363–1372

```
1365 Если (StreamingPolicy && GetWorld()->IsGameWorld())
1367   Возвращает StreamingPolicy->GetStreamingSources()
1370 Объявляет — static TArray<FWorldPartitionStreamingSource> EmptyStreamingSources;
1371 Возвращает EmptyStreamingSources
```

<a id="sym-1362907"></a>

## UWorldPartition::IsServer

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1374 · function

```
bool UWorldPartition::IsServer() const
```

AST · строки 1374–1382

```
1376 Если (UWorld* OwningWorld = GetWorld())
1378   Объявляет — const ENetMode NetMode = OwningWorld->GetNetMode();
1379   Возвращает NetMode == NM_DedicatedServer || NetMode == NM_ListenServer
1381 Возвращает false
```

<a id="sym-1362908"></a>

## UWorldPartition::IsServerStreamingEnabled

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1384 · function

```
bool UWorldPartition::IsServerStreamingEnabled() const
```

AST с фрагментами · строки 1384–1432

```
1387 Если (!bCachedIsServerStreamingEnabled.IsSet())
1389   Объявляет — bool bIsEnabled = false;
1390   Объявляет — UWorld* OwningWorld = GetWorld();
1391   Если (OwningWorld && OwningWorld->IsGameWorld())
1393     Если (ServerStreamingMode == EWorldPartitionServerStreamingMode::ProjectDefault)
1395       Объявляет — UWorldPartition* MainWorldPartition = OwningWorld->GetWorldPartition();
1396       Если (MainWorldPartition && (this != MainWorldPartition))
1398         Записывает в bIsEnabled значение MainWorldPartition->IsServerStreamingEnabled()
1400       Иначе
1402         Выбор ветви — switch (UWorldPartition::GlobalEnableServerStreaming)
1404           Ветка 1
1405             Записывает в bIsEnabled значение true
1406             Выходит из ближайшего цикла или switch — break;
1407           Ветка препроцессора — #if WITH_EDITOR
1408             Ветка 2
1409               Записывает в bIsEnabled значение bIsPIE
1410               Выходит из ближайшего цикла или switch — break;
1415     Иначе
1417       Если ((ServerStreamingMode == EWorldPartitionServerStreamingMode::Enabled) #if WITH_EDITOR || (bIsPIE && (ServerStreamingMode == EWorldPartitionServerStreamingMode::EnabledInPIE)) #endif )
1423         Записывает в bIsEnabled значение true
1428   Записывает в bCachedIsServerStreamingEnabled значение bIsEnabled
1431 Возвращает bCachedIsServerStreamingEnabled.Get(false)
```

<a id="sym-1362909"></a>

## UWorldPartition::IsServerStreamingOutEnabled

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1434 · function

```
bool UWorldPartition::IsServerStreamingOutEnabled() const
```

AST · строки 1434–1464

```
1437 Если (!bCachedIsServerStreamingOutEnabled.IsSet())
1439   Объявляет — bool bEnableServerStreamingOut = false;
1440   Объявляет — UWorld* OwningWorld = GetWorld();
1441   Если (OwningWorld && OwningWorld->IsGameWorld() && IsServerStreamingEnabled())
1443     Если (ServerStreamingMode == EWorldPartitionServerStreamingMode::ProjectDefault)
1445       Объявляет — UWorldPartition* MainWorldPartition = OwningWorld->GetWorldPartition();
1446       Если (MainWorldPartition && (this != MainWorldPartition))
1448         Записывает в bEnableServerStreamingOut значение MainWorldPartition->IsServerStreamingOutEnabled()
1450       Иначе
1452         Записывает в bEnableServerStreamingOut значение UWorldPartition::bGlobalEnableServerStreamingOut
1455     Иначе
1457       Записывает в bEnableServerStreamingOut значение (ServerStreamingOutMode == EWorldPartitionServerStreamingOutMode::Enabled)
1460   Записывает в bCachedIsServerStreamingOutEnabled значение bEnableServerStreamingOut
1463 Возвращает bCachedIsServerStreamingOutEnabled.Get(false)
```

<a id="sym-1362910"></a>

## UWorldPartition::UseMakingVisibleTransactionRequests

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1466 · function

```
bool UWorldPartition::UseMakingVisibleTransactionRequests() const
```

AST · строки 1466–1475

```
1469 Если (!bCachedUseMakingVisibleTransactionRequests.IsSet())
1471   Объявляет — UWorld* OwningWorld = GetWorld();
1472   Записывает в bCachedUseMakingVisibleTransactionRequests значение OwningWorld && OwningWorld->IsGameWorld() && UWorldPartition::bUseMakingVisibleTransactionRequests
1474 Возвращает bCachedUseMakingVisibleTransactionRequests.Get(false)
```

<a id="sym-1362911"></a>

## UWorldPartition::UseMakingInvisibleTransactionRequests

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1477 · function

```
bool UWorldPartition::UseMakingInvisibleTransactionRequests() const
```

AST · строки 1477–1486

```
1480 Если (!bCachedUseMakingInvisibleTransactionRequests.IsSet())
1482   Объявляет — UWorld* OwningWorld = GetWorld();
1483   Записывает в bCachedUseMakingInvisibleTransactionRequests значение OwningWorld && OwningWorld->IsGameWorld() && UWorldPartition::bUseMakingInvisibleTransactionRequests
1485 Возвращает bCachedUseMakingInvisibleTransactionRequests.Get(false)
```

<a id="sym-1362912"></a>

## UWorldPartition::InvalidateVisiblityTransactionRequestCachedVariables

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1488 · function

```
void UWorldPartition::InvalidateVisiblityTransactionRequestCachedVariables()
```

AST · строки 1488–1492

```
1490 Вызывает bCachedUseMakingVisibleTransactionRequests.Reset()
1491 Вызывает bCachedUseMakingInvisibleTransactionRequests.Reset()
```

<a id="sym-1362913"></a>

## UWorldPartition::GetStreamingStateEpoch

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1494 · function

```
int32 UWorldPartition::GetStreamingStateEpoch() const
```

AST · строки 1494–1500

```
1497 Объявляет — const UWorld* OuterWorld = GetTypedOuter<UWorld>();
1498 Объявляет — const AWorldDataLayers* WorldDataLayers = OuterWorld->GetWorldDataLayers();
1499 Возвращает HashCombineFast(StreamingStateEpoch, WorldDataLayers ? WorldDataLayers->GetDataLayersStateEpoch() : 0)
```

<a id="sym-1362914"></a>

## UWorldPartition::IsSimulating

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1502 · function

```
bool UWorldPartition::IsSimulating(bool bIncludeTestEnableSimulationStreamingSource)
```

AST · строки 1502–1509

```
1504 Ветка препроцессора — #if WITH_EDITOR
1505   Возвращает GEditor && GEditor->bIsSimulatingInEditor && GCurrentLevelEditingViewportClient && GCurrentLevelEditingViewportClient->IsSimulateInEditorViewport() && (!bIncludeTestEnableSimulationStreamingSource || UWorldPartition::EnableSimulationStreamingSource)
1506   Ветка препроцессора — #else
1507     Возвращает false
```

<a id="sym-1362915"></a>

## UWorldPartition::OnActorDescInstanceAdded

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1512 · function

```
void UWorldPartition::OnActorDescInstanceAdded(FWorldPartitionActorDescInstance * NewActorDescInstance)
```

AST · строки 1512–1530

```
1514 Если (const UDataLayerManager* ResolvingDataLayerManager = GetResolvingDataLayerManager())
1516   Вызывает ResolvingDataLayerManager->ResolveActorDescInstanceDataLayers(NewActorDescInstance)
1519 Вызывает NewActorDescInstance->SetForceNonSpatiallyLoaded(!IsStreamingEnabledInEditor())
1521 Вызывает HashActorDescInstance(NewActorDescInstance)
1523 Если (ForceLoadedActors)
1525   Вызывает ForceLoadedActors->AddActors({ NewActorDescInstance->GetGuid() })
1528 Обновляет bForceRefreshAlwaysLoaded операцией |= с !NewActorDescInstance->GetIsSpatiallyLoaded()
1529 Записывает в bForceRefreshEditor значение true
```

<a id="sym-1362916"></a>

## UWorldPartition::OnActorDescInstanceRemoved

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1532 · function

```
void UWorldPartition::OnActorDescInstanceRemoved(FWorldPartitionActorDescInstance * ActorDescInstance)
```

AST · строки 1532–1548

```
1534 Если (PinnedActors)
1536   Вызывает PinnedActors->RemoveActors({ FWorldPartitionHandle(ActorDescInstance->GetContainerInstance(), ActorDescInstance->GetGuid()) })
1539 Вызывает UnhashActorDescInstance(ActorDescInstance)
1541 Если (ForceLoadedActors)
1543   Вызывает ForceLoadedActors->RemoveActors({ ActorDescInstance->GetGuid() })
1546 Обновляет bForceRefreshAlwaysLoaded операцией |= с !ActorDescInstance->GetIsSpatiallyLoaded()
1547 Записывает в bForceRefreshEditor значение true
```

<a id="sym-1362917"></a>

## UWorldPartition::OnActorDescInstanceUpdating

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1550 · function

```
void UWorldPartition::OnActorDescInstanceUpdating(FWorldPartitionActorDescInstance * ActorDescInstance)
```

Передаёт управление UnhashActorDescInstance с аргументами ActorDescInstance. Сам вызов записан как отдельная инструкция.

AST · строки 1550–1553

```
1552 Вызывает UnhashActorDescInstance(ActorDescInstance)
```

<a id="sym-1362918"></a>

## UWorldPartition::OnActorDescInstanceUpdated

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1555 · function

```
void UWorldPartition::OnActorDescInstanceUpdated(FWorldPartitionActorDescInstance * ActorDescInstance)
```

AST · строки 1555–1565

```
1557 Если (const UDataLayerManager* ResolvingDataLayerManager = GetResolvingDataLayerManager())
1559   Вызывает ResolvingDataLayerManager->ResolveActorDescInstanceDataLayers(ActorDescInstance)
1562 Вызывает HashActorDescInstance(ActorDescInstance)
1564 Записывает в bForceRefreshEditor значение true
```

<a id="sym-1362919"></a>

## UWorldPartition::ShouldHashUnhashActorDescInstances

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1567 · function

```
bool UWorldPartition::ShouldHashUnhashActorDescInstances() const
```

AST · строки 1567–1573

```
1569 Объявляет — const bool bIsEditor = !GetWorld()->IsGameWorld();
1570 Объявляет — const bool bIsCooking = IsRunningCookCommandlet();
1571 Объявляет — const bool bHashActorDescs = EditorHash && bIsEditor && !bIsCooking;
1572 Возвращает bHashActorDescs
```

<a id="sym-1362920"></a>

## UWorldPartition::InitializeActorDescContainerEditorStreaming

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1575 · function

```
void UWorldPartition::InitializeActorDescContainerEditorStreaming(UActorDescContainerInstance * InActorDescContainerInstance)
```

AST · строки 1575–1603

```
1577 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InitializeActorDescContainerEditorStreaming)
1579 Объявляет — const bool bHashActorDescs = ShouldHashUnhashActorDescInstances();
1580 Объявляет — const bool bIsStreamingEnabled = IsStreamingEnabledInEditor();
1582 Объявляет — TArray<FGuid> ForceLoadedActorGuids;
1583 Цикл — for (UActorDescContainerInstance::TIterator<> It(InActorDescContainerInstance); It; ++It)
1585   Вызывает It->SetForceNonSpatiallyLoaded(!bIsStreamingEnabled)
1587   Если (ForceLoadedActors)
1589     Вызывает ForceLoadedActorGuids.Add(It->GetGuid())
1592   Если (bHashActorDescs)
1594     Вызывает HashActorDescInstance(*It)
1598 Если (ForceLoadedActorGuids.Num())
1600   Вызывает check(ForceLoadedActors)
1601   Вызывает ForceLoadedActors->AddActors(ForceLoadedActorGuids)
```

<a id="sym-1362921"></a>

## UWorldPartition::OnBeginPlay

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1606 · function

```
void UWorldPartition::OnBeginPlay()
```

Передаёт управление RuntimeHash->OnBeginPlay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1606–1609

```
1608 Вызывает RuntimeHash->OnBeginPlay()
```

<a id="sym-1362922"></a>

## UWorldPartition::GetInstanceTransform

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1611 · function

```
const FTransform & UWorldPartition::GetInstanceTransform() const
```

Границы Ctags · строки 1611–1614

```
1613 Возвращает InstanceTransform.IsSet() ? InstanceTransform.GetValue() : FTransform::Identity
```

<a id="sym-1362923"></a>

## UWorldPartition::SetEnableStreaming

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1617 · function

```
void UWorldPartition::SetEnableStreaming(bool bInEnableStreaming)
```

AST · строки 1617–1628

```
1619 Если (bEnableStreaming != bInEnableStreaming)
1621   Объявляет — const FScopedTransaction Transaction(LOCTEXT("EditorWorldPartitionSetEnableStreaming", "Set WorldPartition EnableStreaming"));
1623   Вызывает SetFlags(RF_Transactional)
1624   Вызывает Modify()
1625   Записывает в bEnableStreaming значение bInEnableStreaming
1626   Вызывает OnEnableStreamingChanged()
```

<a id="sym-1362924"></a>

## UWorldPartition::OnEnableStreamingChanged

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1630 · function

```
void UWorldPartition::OnEnableStreamingChanged()
```

AST · строки 1630–1651

```
1632 Цикл — for (FActorDescContainerInstanceCollection::TIterator<> Iterator(this); Iterator; ++Iterator)
1634   Вызывает UnhashActorDescInstance(*Iterator)
1635   Вызывает Iterator->SetForceNonSpatiallyLoaded(!IsStreamingEnabledInEditor())
1636   Вызывает HashActorDescInstance(*Iterator)
1639 Объявляет — FLoaderAdapterAlwaysLoadedActors* OldAlwaysLoadedActors = AlwaysLoadedActors;
1641 Записывает в AlwaysLoadedActors значение new FLoaderAdapterAlwaysLoadedActors(GetTypedOuter<UWorld>())
1642 Вызывает AlwaysLoadedActors->Load()
1644 Вызывает OldAlwaysLoadedActors->Unload()
1645 Операция — delete OldAlwaysLoadedActors
1647 Если (WorldPartitionEditor)
1649   Вызывает WorldPartitionEditor->Reconstruct()
```

<a id="sym-1362925"></a>

## UWorldPartition::OnEnableLoadingInEditorChanged

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1653 · function

```
void UWorldPartition::OnEnableLoadingInEditorChanged()
```

AST · строки 1653–1679

```
1655 Если (ForceLoadedActors)
1657   Операция — delete ForceLoadedActors
1658   Записывает в ForceLoadedActors значение nullptr
1661 Если (!IWorldPartitionEditorModule::Get().GetEnableLoadingInEditor())
1663   Объявляет — UWorld* OuterWorld = GetTypedOuter<UWorld>();
1664   Вызывает check(OuterWorld)
1666   Записывает в ForceLoadedActors значение new FLoaderAdapterActorList(OuterWorld)
1668   Объявляет — TArray<FGuid> ForceLoadedActorGuids;
1669   Цикл — for (FActorDescContainerInstanceCollection::TIterator<> Iterator(this); Iterator; ++Iterator)
1671     Вызывает ForceLoadedActorGuids.Add(Iterator->GetGuid())
1674   Если (ForceLoadedActorGuids.Num())
1676     Вызывает ForceLoadedActors->AddActors(ForceLoadedActorGuids)
```

<a id="sym-1362926"></a>

## UWorldPartition::HashActorDescInstance

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1681 · function

```
void UWorldPartition::HashActorDescInstance(FWorldPartitionActorDescInstance * ActorDescInstance)
```

AST · строки 1681–1690

```
1683 Вызывает check(ActorDescInstance)
1684 Вызывает check(EditorHash)
1686 Объявляет — FWorldPartitionHandle ActorHandle(ActorDescInstance);
1687 Вызывает EditorHash->HashActor(ActorHandle)
1689 Записывает в bShouldCheckEnableStreamingWarning значение IsMainWorldPartition()
```

<a id="sym-1362927"></a>

## UWorldPartition::UnhashActorDescInstance

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1692 · function

```
void UWorldPartition::UnhashActorDescInstance(FWorldPartitionActorDescInstance * ActorDescInstance)
```

AST · строки 1692–1699

```
1694 Вызывает check(ActorDescInstance)
1695 Вызывает check(EditorHash)
1697 Объявляет — FWorldPartitionHandle ActorHandle(ActorDescInstance);
1698 Вызывает EditorHash->UnhashActor(ActorHandle)
```

<a id="sym-1362928"></a>

## UWorldPartition::IsStreamingEnabledInEditor

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1701 · function

```
bool UWorldPartition::IsStreamingEnabledInEditor() const
```

AST · строки 1701–1704

```
1703 Возвращает bOverrideEnableStreamingInEditor.IsSet() ? *bOverrideEnableStreamingInEditor : IsStreamingEnabled()
```

<a id="sym-1362929"></a>

## UWorldPartition::Serialize

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1707 · function

```
void UWorldPartition::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 1707–1741

```
1709 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
1710 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
1712 Вызывает Super::Serialize(Ar)
1714 Ветка препроцессора — #if WITH_EDITOR
1715   Если (Ar.GetPortFlags() & PPF_DuplicateForPIE)
1717     Операция — Ar << ExternalDataLayerManager
1718     Операция — Ar << StreamingPolicy
1719     Операция — Ar << GeneratedLevelStreamingPackageNames
1720     Операция — Ar << bIsPIE
1722   Фрагмент с неоднозначным синтаксисом — else
1725 Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::WorldPartitionSerializeStreamingPolicyOnCook)
1727   Объявляет — bool bCooked = Ar.IsCooking();
1728   Операция — Ar << bCooked
1730   Если (bCooked)
1732     Операция — Ar << StreamingPolicy
1736 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WorldPartitionDataLayersLogicOperatorAdded)
1738   Записывает в DataLayersLogicOperator значение EWorldPartitionDataLayersLogicOperator::Or
```

<a id="sym-1362930"></a>

## UWorldPartition::PostLoad

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1743 · function

```
void UWorldPartition::PostLoad()
```

AST · строки 1743–1754

```
1745 Вызывает Super::PostLoad()
1747 Ветка препроцессора — #if WITH_EDITOR
1749   Если (!HasAnyFlags(RF_ClassDefaultObject | RF_Transactional))
1751     Вызывает SetFlags(RF_Transactional)
```

<a id="sym-1362931"></a>

## UWorldPartition::GetWorld

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1756 · function

```
UWorld * UWorldPartition::GetWorld() const
```

AST · строки 1756–1763

```
1758 Если (World)
1760   Возвращает World
1762 Возвращает Super::GetWorld()
```

<a id="sym-1362932"></a>

## UWorldPartition::ResolveSubobject

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1765 · function

```
bool UWorldPartition::ResolveSubobject(const TCHAR * SubObjectPath,UObject * & OutObject,bool bLoadIfExists)
```

AST с фрагментами · строки 1765–1810

```
1767 Если (GetWorld())
1769   Если (GetWorld()->IsGameWorld())
1771     Если (StreamingPolicy)
1773       Если (UObject* SubObject = StreamingPolicy->GetSubObject(SubObjectPath))
1775         Записывает в OutObject значение SubObject
1776         Возвращает true
1778       Иначе
1780         Записывает в OutObject значение nullptr
1784   Ветка препроцессора — #if WITH_EDITOR
1785     Операция — else { // Support for subobjects such as Actor.Component FString SubObjectName; FString SubObjectContext; if (!FString(SubObjectPath).Split(TEXT("."), &SubObjectContext, &SubObjectName)) { SubObjectContext = SubObjectPath; } if (const FWorldPartitionActorDescInstance* ActorDescInstance = GetActorDescInstanceByPath(SubObjectContext)) { if (bLoadIfExists) { LoadedSubobjects.Emplace(this, ActorDescInstance->GetGuid()); } OutObject = StaticFindObject(UObject::StaticClass(), GetWorld()->PersistentLevel, SubObjectPath); return true; } }
1809 Возвращает false
```

<a id="sym-1362933"></a>

## UWorldPartition::BeginDestroy

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1812 · function

```
void UWorldPartition::BeginDestroy()
```

AST · строки 1812–1824

```
1814 Вызывает check(InitState == EWorldPartitionInitState::Uninitialized)
1816 Ветка препроцессора — #if WITH_EDITOR
1817   Если (HasAnyFlags(RF_ClassDefaultObject) && !HasAnyFlags(RF_ImmutableDefaultObject) && IsRunningCookCommandlet())
1819     Вызывает FWorldCookPackageSplitter::UnregisterCookPackageSubSplitterFactory(GetClass())
1823 Вызывает Super::BeginDestroy()
```

<a id="sym-1362934"></a>

## UWorldPartition::AddReferencedObjects

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1826 · function

```
void UWorldPartition::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 1826–1855

```
1828 Ветка препроцессора — #if WITH_EDITOR
1829   Объявляет — UWorldPartition* This = CastChecked<UWorldPartition>(InThis);
1835   Если (This->ExternalDirtyActorsTracker.IsValid() && IsGarbageCollecting())
1837     Вызывает Collector.AllowEliminatingReferences(false)
1838     Перебор — for (auto& [WeakActor, Value] : This->ExternalDirtyActorsTracker->GetDirtyActors())
1840       Если (TObjectPtr<AActor> Actor = WeakActor.Get(true))
1842         Вызывает Collector.AddReferencedObject(Actor)
1845     Вызывает Collector.AllowEliminatingReferences(true)
1848   Перебор — for (TObjectPtr<UActorDescContainerInstance>& ContainerInstance : This->ActorDescContainerInstanceCollection)
1850     Вызывает Collector.AddReferencedObject(ContainerInstance)
1854 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-1362935"></a>

## UWorldPartition::Tick

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1857 · function

```
void UWorldPartition::Tick(float DeltaSeconds)
```

AST · строки 1857–1940

```
1859 Ветка препроцессора — #if WITH_EDITOR
1860   Если (EditorHash)
1862     Вызывает EditorHash->Tick(DeltaSeconds)
1866   Если (bForceRefreshAlwaysLoaded)
1868     Если (AlwaysLoadedActors)
1870       Вызывает AlwaysLoadedActors->RefreshLoadedState()
1873     Записывает в bForceRefreshAlwaysLoaded значение false
1876   Если (ExternalDirtyActorsTracker)
1878     Вызывает ExternalDirtyActorsTracker->Tick(DeltaSeconds)
1881   Если (bForceRefreshEditor)
1883     Если (WorldPartitionEditor)
1885       Вызывает WorldPartitionEditor->Refresh()
1888     Записывает в bForceRefreshEditor значение false
1891   Если (bShouldCheckEnableStreamingWarning)
1893     Записывает в bShouldCheckEnableStreamingWarning значение false
1895     Если (!IsStreamingEnabled() && SupportsStreaming())
1897       Записывает в bEnablingStreamingJustified значение false
1899       Объявляет — FBox AllActorsBounds(ForceInit);
1900       Цикл — for (FActorDescContainerInstanceCollection::TConstIterator<> Iterator(this); Iterator; ++Iterator)
1902         Если (Iterator->GetActorDesc()->GetIsSpatiallyLoadedRaw() || Iterator->GetActorNativeClass()->IsChildOf<ALandscapeProxy>())
1904           Объявляет — const FBox EditorBounds = Iterator->GetEditorBounds();
1905           Если (EditorBounds.IsValid)
1907             Обновляет AllActorsBounds операцией += с EditorBounds
1910             Если (AllActorsBounds.GetSize().GetMax() >= UWorldPartition::WorldExtentToEnableStreaming)
1912               Записывает в bEnablingStreamingJustified значение true
1913               Выходит из ближайшего цикла или switch — break;
1921   Если (RuntimeCellsTransformerStackTimes.Num())
1923     Обновляет RuntimeCellsTransformerStackDumpTime операцией += с DeltaSeconds
1925     Если (RuntimeCellsTransformerStackDumpTime > 10.0f)
1927       Вызывает RuntimeCellsTransformerStackTimes.ValueSort([](const TPair<double, int32>& A, const TPair<double, int32>& B) { return B.Key < A.Key; } )
1929       Вызывает UE_LOGF(LogWorldPartition, Log, "Runtime cells transformer stack per-cell stats:")
1930       Перебор — for (TPair<UClass*, TPair<double, int32>>& StatsPair : RuntimeCellsTransformerStackTimes)
1932         Вызывает UE_LOGF(LogWorldPartition, Log, "\t%ls: %ls", *StatsPair.Key->GetName(), *FPlatformTime::PrettyTime(StatsPair.Value.Key / (double)StatsPair.Value.Value))
1935       Вызывает RuntimeCellsTransformerStackTimes.Empty()
1936       Записывает в RuntimeCellsTransformerStackDumpTime значение 0.0f
```

<a id="sym-1362936"></a>

## UWorldPartition::Tick::__anona0e558cb0b02

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1927 · function

```
UWorldPartition::Tick::__anona0e558cb0b02(const TPair<double, int32>& A, const TPair<double, int32>& B)
```

Лямбда AST · строки 1927–1927

```
1927 Захват лямбды — []
1927 Возвращает B.Key < A.Key
```

<a id="sym-1362937"></a>

## UWorldPartition::IsExternalStreamingObjectInjected

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1942 · function

```
bool UWorldPartition::IsExternalStreamingObjectInjected(URuntimeHashExternalStreamingObjectBase * InExternalStreamingObject) const
```

Возвращает результат RuntimeHash->IsExternalStreamingObjectInjected с аргументами InExternalStreamingObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1942–1945

```
1944 Возвращает RuntimeHash->IsExternalStreamingObjectInjected(InExternalStreamingObject)
```

<a id="sym-1362938"></a>

## UWorldPartition::InjectExternalStreamingObject

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1947 · function

```
bool UWorldPartition::InjectExternalStreamingObject(URuntimeHashExternalStreamingObjectBase * InExternalStreamingObject)
```

AST · строки 1947–1967

```
1949 Вызывает OnPreChangeStreamingContent()
1950 Объявляет — bool bInjected = RuntimeHash->InjectExternalStreamingObject(InExternalStreamingObject);
1951 Если (bInjected)
1953   Если (StreamingPolicy)
1955     Вызывает StreamingPolicy->InjectExternalStreamingObject(InExternalStreamingObject)
1957   Вызывает GetWorld()->GetSubsystem<UWorldPartitionHLODRuntimeSubsystem>()->OnExternalStreamingObjectInjected(InExternalStreamingObject)
1958   Операция — ++StreamingStateEpoch
1960   Ветка препроцессора — #if DO_CHECK
1961     Вызывает check(InExternalStreamingObject->TargetInjectedWorldPartition.IsExplicitlyNull())
1962     Записывает в InExternalStreamingObject->TargetInjectedWorldPartition значение this
1966 Возвращает bInjected
```

<a id="sym-1362939"></a>

## UWorldPartition::RemoveExternalStreamingObject

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1969 · function

```
bool UWorldPartition::RemoveExternalStreamingObject(URuntimeHashExternalStreamingObjectBase * InExternalStreamingObject)
```

AST · строки 1969–1990

```
1971 Вызывает OnPreChangeStreamingContent()
1972 Объявляет — bool bRemoved = RuntimeHash->RemoveExternalStreamingObject(InExternalStreamingObject);
1973 Если (bRemoved)
1975   Ветка препроцессора — #if DO_CHECK
1976     Вызывает check(InExternalStreamingObject->TargetInjectedWorldPartition.IsValid())
1977     Записывает в InExternalStreamingObject->TargetInjectedWorldPartition значение nullptr
1980   Если (StreamingPolicy)
1982     Вызывает StreamingPolicy->RemoveExternalStreamingObject(InExternalStreamingObject)
1985   Вызывает GetWorld()->GetSubsystem<UWorldPartitionHLODRuntimeSubsystem>()->OnExternalStreamingObjectRemoved(InExternalStreamingObject)
1986   Операция — ++StreamingStateEpoch
1989 Возвращает bRemoved
```

<a id="sym-1362940"></a>

## UWorldPartition::GetIntersectingCells

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 1992 · function

```
bool UWorldPartition::GetIntersectingCells(const TArray<FWorldPartitionStreamingQuerySource> & InSources,TArray<const IWorldPartitionCell * > & OutCells) const
```

AST · строки 1992–1999

```
1994 Если (StreamingPolicy)
1996   Возвращает StreamingPolicy->GetIntersectingCells(InSources, OutCells)
1998 Возвращает false
```

<a id="sym-1362941"></a>

## UWorldPartition::CanAddCellToWorld

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2001 · function

```
bool UWorldPartition::CanAddCellToWorld(const IWorldPartitionCell * InCell) const
```

AST · строки 2001–2011

```
2003 Если (GetWorld()->IsGameWorld() && StreamingPolicy)
2005   Если (const UWorldPartitionRuntimeCell* Cell = Cast<const UWorldPartitionRuntimeCell>(InCell))
2007     Возвращает StreamingPolicy->CanAddCellToWorld(Cell)
2010 Возвращает true
```

<a id="sym-1362942"></a>

## UWorldPartition::IsStreamingCompleted

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2013 · function

```
bool UWorldPartition::IsStreamingCompleted(const TArray<FWorldPartitionStreamingSource> * InStreamingSources) const
```

AST · строки 2013–2021

```
2015 Если (GetWorld()->IsGameWorld() && StreamingPolicy)
2017   Операция — ++StreamingStateEpoch
2018   Возвращает StreamingPolicy->IsStreamingCompleted(InStreamingSources)
2020 Возвращает true
```

<a id="sym-1362943"></a>

## UWorldPartition::IsStreamingCompleted

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2023 · function

```
bool UWorldPartition::IsStreamingCompleted(EWorldPartitionRuntimeCellState QueryState,const TArray<FWorldPartitionStreamingQuerySource> & QuerySources,bool bExactState) const
```

AST · строки 2023–2032

```
2025 Если (GetWorld()->IsGameWorld() && StreamingPolicy)
2027   Операция — ++StreamingStateEpoch
2028   Возвращает StreamingPolicy->IsStreamingCompleted(QueryState, QuerySources, bExactState)
2031 Возвращает true
```

<a id="sym-1362944"></a>

## UWorldPartition::OnCellShown

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2034 · function

```
void UWorldPartition::OnCellShown(const UWorldPartitionRuntimeCell * InCell)
```

AST · строки 2034–2046

```
2036 Вызывает check(IsInitialized())
2038 Если (GetWorld()->IsGameWorld())
2040   Если (IsStreamingEnabled())
2042     Вызывает GetWorld()->GetSubsystem<UWorldPartitionHLODRuntimeSubsystem>()->OnCellShown(InCell)
2044   Вызывает StreamingPolicy->OnCellShown(InCell)
```

<a id="sym-1362945"></a>

## UWorldPartition::OnCellHidden

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2048 · function

```
void UWorldPartition::OnCellHidden(const UWorldPartitionRuntimeCell * InCell)
```

AST · строки 2048–2060

```
2050 Вызывает check(IsInitialized())
2052 Если (GetWorld()->IsGameWorld())
2054   Если (IsStreamingEnabled())
2056     Вызывает GetWorld()->GetSubsystem<UWorldPartitionHLODRuntimeSubsystem>()->OnCellHidden(InCell)
2058   Вызывает StreamingPolicy->OnCellHidden(InCell)
```

<a id="sym-1362946"></a>

## UWorldPartition::DrawRuntimeHash2D

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2062 · function

```
bool UWorldPartition::DrawRuntimeHash2D(FWorldPartitionDraw2DContext & DrawContext)
```

Возвращает результат StreamingPolicy->DrawRuntimeHash2D с аргументами DrawContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2062–2065

```
2064 Возвращает StreamingPolicy->DrawRuntimeHash2D(DrawContext)
```

<a id="sym-1362947"></a>

## UWorldPartition::DrawRuntimeHash3D

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2067 · function

```
void UWorldPartition::DrawRuntimeHash3D()
```

Передаёт управление StreamingPolicy->DrawRuntimeHash3D без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2067–2070

```
2069 Вызывает StreamingPolicy->DrawRuntimeHash3D()
```

<a id="sym-1362948"></a>

## UWorldPartition::DrawRuntimeCellsDetails

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2072 · function

```
void UWorldPartition::DrawRuntimeCellsDetails(class UCanvas * Canvas,FVector2D & Offset)
```

Передаёт управление StreamingPolicy->DrawRuntimeCellsDetails с аргументами Canvas, Offset. Сам вызов записан как отдельная инструкция.

AST · строки 2072–2075

```
2074 Вызывает StreamingPolicy->DrawRuntimeCellsDetails(Canvas, Offset)
```

<a id="sym-1362949"></a>

## UWorldPartition::GetStreamingPerformance

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2077 · function

```
EWorldPartitionStreamingPerformance UWorldPartition::GetStreamingPerformance() const
```

Возвращает результат StreamingPolicy->GetStreamingPerformance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2077–2080

```
2079 Возвращает StreamingPolicy->GetStreamingPerformance()
```

<a id="sym-1362950"></a>

## UWorldPartition::IsStreamingInEnabled

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2082 · function

```
bool UWorldPartition::IsStreamingInEnabled() const
```

AST · строки 2082–2089

```
2084 Если (IsServer() && !IsServerStreamingEnabled())
2086   Возвращает true
2088 Возвращает bStreamingInEnabled
```

<a id="sym-1362951"></a>

## UWorldPartition::DisableStreamingIn

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2091 · function

```
void UWorldPartition::DisableStreamingIn()
```

AST · строки 2091–2095

```
2093 Вызывает UE_CLOGF(!bStreamingInEnabled, LogWorldPartition, Warning, "UWorldPartition::DisableStreamingIn called while streaming was already disabled.")
2094 Записывает в bStreamingInEnabled значение false
```

<a id="sym-1362952"></a>

## UWorldPartition::EnableStreamingIn

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2097 · function

```
void UWorldPartition::EnableStreamingIn()
```

AST · строки 2097–2101

```
2099 Вызывает UE_CLOGF(bStreamingInEnabled, LogWorldPartition, Warning, "UWorldPartition::EnableStreamingIn called while streaming was already enabled.")
2100 Записывает в bStreamingInEnabled значение true
```

<a id="sym-1362953"></a>

## UWorldPartition::ConvertEditorPathToRuntimePath

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2103 · function

```
bool UWorldPartition::ConvertEditorPathToRuntimePath(const FSoftObjectPath & InPath,FSoftObjectPath & OutPath) const
```

AST · строки 2103–2106

```
2105 Возвращает StreamingPolicy ? StreamingPolicy->ConvertEditorPathToRuntimePath(InPath, OutPath) : false
```

<a id="sym-1362954"></a>

## UWorldPartition::DrawRuntimeHashPreview

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2109 · function

```
void UWorldPartition::DrawRuntimeHashPreview()
```

Передаёт управление RuntimeHash->DrawPreview без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2109–2112

```
2111 Вызывает RuntimeHash->DrawPreview()
```

<a id="sym-1362955"></a>

## UWorldPartition::GetUserLoadedEditorRegions

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2114 · function

```
TArray<FBox> UWorldPartition::GetUserLoadedEditorRegions() const
```

AST · строки 2114–2129

```
2116 Объявляет — TArray<FBox> Result;
2118 Перебор — for (UWorldPartitionEditorLoaderAdapter* EditorLoaderAdapter : RegisteredEditorLoaderAdapters)
2120   Объявляет — IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = EditorLoaderAdapter->GetLoaderAdapter();
2121   Вызывает check(LoaderAdapter)
2122   Если (LoaderAdapter->GetBoundingBox().IsSet() && LoaderAdapter->IsLoaded() && LoaderAdapter->GetUserCreated())
2124     Вызывает Result.Add(*LoaderAdapter->GetBoundingBox())
2128 Возвращает Result
```

<a id="sym-1362956"></a>

## UWorldPartition::SavePerUserSettings

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2131 · function

```
void UWorldPartition::SavePerUserSettings()
```

AST · строки 2131–2157

```
2133 Вызывает check(IsMainWorldPartition())
2135 Если (GIsEditor && !World->IsGameWorld() && !IsRunningCommandlet() && !IsEngineExitRequested())
2137   Вызывает GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->SetEditorLoadedRegions(GetWorld(), GetUserLoadedEditorRegions())
2139   Объявляет — TArray<FName> EditorLoadedLocationVolumes;
2140   Цикл — for (FActorDescContainerInstanceCollection::TConstIterator<> Iterator(this); Iterator; ++Iterator)
2142     Если (ALocationVolume* LocationVolume = Cast<ALocationVolume>(Iterator->GetActor()); IsValid(LocationVolume))
2144       Вызывает check(LocationVolume->GetClass()->ImplementsInterface(UWorldPartitionActorLoaderInterface::StaticClass()))
2146       Объявляет — IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = Cast<IWorldPartitionActorLoaderInterface>(LocationVolume)->GetLoaderAdapter();
2147       Вызывает check(LoaderAdapter)
2149       Если (LoaderAdapter->IsLoaded() && LoaderAdapter->GetUserCreated())
2151         Вызывает EditorLoadedLocationVolumes.Add(LocationVolume->GetFName())
2155   Вызывает GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->SetEditorLoadedLocationVolumes(GetWorld(), EditorLoadedLocationVolumes)
```

<a id="sym-1362957"></a>

## UWorldPartition::DumpActorDescs

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2159 · function

```
void UWorldPartition::DumpActorDescs(const FString & Path)
```

AST · строки 2159–2219

```
2161 Если (FArchive* LogFile = IFileManager::Get().CreateFileWriter(*Path))
2163   Объявляет — TArray<TPair<const FWorldPartitionActorDescInstance*, uint32>> ActorDescInstances;
2164   Объявляет — TFunction<void(const UActorDescContainerInstance*, uint32)> DumpContainerInstanceActors = [&ActorDescInstances, &DumpContainerInstanceActors](const UActorDescContainerInstance* ContainerInstance, uint32 Depth) { TArray<const FWorldPartitionActorDescInstance*> SortedActorDescInstances; for (UActorDescContainerInstance::TConstIterator<> It(ContainerInstance); It; ++It) { SortedActorDescInstances.Add(*It); } SortedActorDescInstances.Sort([](const FWorldPartitionActorDescInstance& A, const FWorldPartitionActorDescInstance& B) { return A.GetGuid() < B.GetGuid(); }); for (const FWorldPartitionActorDescInstance* ActorDescInstance : SortedActorDescInstances) { ActorDescInstances.Emplace(ActorDescInstance, Depth); if (ActorDescInstance->IsChildContainerInstance()) { FWorldPartitionActorDesc::FContainerInstance ContainerInstanceDesc; if (ActorDescInstance->GetChildContainerInstance(ContainerInstanceDesc)) { UE_LOGF(LogWorldPartition, Log, "%ls%ls=%d", FCString::Tab(Depth), *ContainerInstanceDesc.ContainerInstance->GetContainerPackage().ToString(), ContainerInstanceDesc.ContainerInstance->GetActorsByGuid().Num()); DumpContainerInstanceActors(ContainerInstanceDesc.ContainerInstance, Depth + 1); } } } };
2193   Объявляет — TArray<const UActorDescContainerInstance*> SortedActorDescContainerInstances;
2194   Вызывает ForEachActorDescContainerInstance([&SortedActorDescContainerInstances](const UActorDescContainerInstance* InActorDescContainerInstance) { SortedActorDescContainerInstances.Add(InActorDescContainerInstance); })
2199   Вызывает SortedActorDescContainerInstances.Sort([](const UActorDescContainerInstance& A, const UActorDescContainerInstance& B) { return A.GetContentBundleGuid() < B.GetContentBundleGuid(); })
2204   Перебор — for (const UActorDescContainerInstance* ActorDescContainerInstanceIt : SortedActorDescContainerInstances)
2206     Вызывает DumpContainerInstanceActors(ActorDescContainerInstanceIt, 0)
2209   Объявляет — TMap<FName, FString> DataLayersDumpString = GetDataLayersDumpString(this);
2210   Перебор — for (const TPair<const FWorldPartitionActorDescInstance*, uint32>& Iterator : ActorDescInstances)
2212     Объявляет — FString LineEntry = FString::Printf(TEXT("%s%s"), FCString::Tab(Iterator.Value), *GetActorDescDumpString(Iterator.Key, DataLayersDumpString));
2213     Вызывает LogFile->Serialize(TCHAR_TO_ANSI(*LineEntry), LineEntry.Len())
2216   Вызывает LogFile->Close()
2217   Операция — delete LogFile
```

<a id="sym-1362958"></a>

## UWorldPartition::DumpActorDescs::__anona0e558cb0c02

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2165 · function

```
UWorldPartition::DumpActorDescs::__anona0e558cb0c02(const UActorDescContainerInstance* ContainerInstance, uint32 Depth)
```

Лямбда AST · строки 2165–2191

```
2164 Захват лямбды — [&ActorDescInstances, &DumpContainerInstanceActors]
2166 Объявляет — TArray<const FWorldPartitionActorDescInstance*> SortedActorDescInstances;
2167 Цикл — for (UActorDescContainerInstance::TConstIterator<> It(ContainerInstance); It; ++It)
2169   Вызывает SortedActorDescInstances.Add(*It)
2172 Вызывает SortedActorDescInstances.Sort([](const FWorldPartitionActorDescInstance& A, const FWorldPartitionActorDescInstance& B) { return A.GetGuid() < B.GetGuid(); })
2177 Перебор — for (const FWorldPartitionActorDescInstance* ActorDescInstance : SortedActorDescInstances)
2179   Вызывает ActorDescInstances.Emplace(ActorDescInstance, Depth)
2181   Если (ActorDescInstance->IsChildContainerInstance())
2183     Объявляет — FWorldPartitionActorDesc::FContainerInstance ContainerInstanceDesc;
2184     Если (ActorDescInstance->GetChildContainerInstance(ContainerInstanceDesc))
2186       Вызывает UE_LOGF(LogWorldPartition, Log, "%ls%ls=%d", FCString::Tab(Depth), *ContainerInstanceDesc.ContainerInstance->GetContainerPackage().ToString(), ContainerInstanceDesc.ContainerInstance->GetActorsByGuid().Num())
2187       Вызывает DumpContainerInstanceActors(ContainerInstanceDesc.ContainerInstance, Depth + 1)
```

<a id="sym-1362959"></a>

## UWorldPartition::DumpActorDescs::__anona0e558cb0c02::__anona0e558cb0d02

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2173 · function

```
UWorldPartition::DumpActorDescs::__anona0e558cb0c02::__anona0e558cb0d02(const FWorldPartitionActorDescInstance& A, const FWorldPartitionActorDescInstance& B)
```

Лямбда AST · строки 2173–2175

```
2172 Захват лямбды — []
2174 Возвращает A.GetGuid() < B.GetGuid()
```

<a id="sym-1362960"></a>

## UWorldPartition::DumpActorDescs::__anona0e558cb0e02

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2195 · function

```
UWorldPartition::DumpActorDescs::__anona0e558cb0e02(const UActorDescContainerInstance* InActorDescContainerInstance)
```

Лямбда AST · строки 2195–2197

```
2194 Захват лямбды — [&SortedActorDescContainerInstances]
2196 Вызывает SortedActorDescContainerInstances.Add(InActorDescContainerInstance)
```

<a id="sym-1362961"></a>

## UWorldPartition::DumpActorDescs::__anona0e558cb0f02

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2200 · function

```
UWorldPartition::DumpActorDescs::__anona0e558cb0f02(const UActorDescContainerInstance& A, const UActorDescContainerInstance& B)
```

Лямбда AST · строки 2200–2202

```
2199 Захват лямбды — []
2201 Возвращает A.GetContentBundleGuid() < B.GetContentBundleGuid()
```

<a id="sym-1362962"></a>

## UWorldPartition::AppendAssetRegistryTags

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2223 · function

```
void UWorldPartition::AppendAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 2223–2250

```
2225 Объявляет — static const FName NAME_LevelIsPartitioned("LevelIsPartitioned");
2226 Вызывает Context.AddTag(FAssetRegistryTag(NAME_LevelIsPartitioned, TEXT("1"), FAssetRegistryTag::TT_Hidden))
2228 Если (!IsStreamingEnabled())
2230   Объявляет — static const FName NAME_LevelHasStreamingDisabled("LevelHasStreamingDisabled");
2231   Вызывает Context.AddTag(FAssetRegistryTag(NAME_LevelHasStreamingDisabled, TEXT("1"), FAssetRegistryTag::TT_Hidden))
2235 Если (WorldExternalActorReferences.Num())
2237   Объявляет — TStringBuilder<256> StringBuilder;
2238   Перебор — for (const ActorsReferencesUtils::FActorReference& ActorReference : WorldExternalActorReferences)
2240     Вызывает StringBuilder.Append(ActorReference.Actor->GetActorGuid().ToString(EGuidFormats::Short))
2241     Вызывает StringBuilder.AppendChar(TEXT(','))
2243   Вызывает StringBuilder.RemoveSuffix(1)
2245   Объявляет — static const FName NAME_WorldExternalActorsReferences("WorldExternalActorsReferences");
2246   Вызывает Context.AddTag(FAssetRegistryTag(NAME_WorldExternalActorsReferences, FString(StringBuilder), FAssetRegistryTag::TT_Hidden))
2248   Вызывает WorldExternalActorReferences.Empty()
```

<a id="sym-1362963"></a>

## UWorldPartition::RegisterActorDescContainerInstance

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2252 · function

```
UActorDescContainerInstance * UWorldPartition::RegisterActorDescContainerInstance(const UActorDescContainerInstance::FInitializeParams & InParams)
```

AST · строки 2252–2340

```
2254 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartition::RegisterActorDescContainer)
2255 Объявляет — const bool bIsEditor = !World->IsGameWorld();
2256 Объявляет — const bool bIsGameWorld = !bIsEditor;
2257 Объявляет — const bool bIsCooking = IsRunningCookCommandlet();
2258 Объявляет — const bool bIsStreamedLevel = ULevelStreaming::FindStreamingLevel(GetTypedOuter<ULevel>()) != nullptr;
2260 Если (!Contains(InParams.ContainerPackageName))
2263   Объявляет — const bool bCreateContainerInstanceHierarchy = IsMainWorldPartition() || (bIsGameWorld && bIsStreamedLevel) || InParams.bCreateContainerInstanceHierarchy;
2264   Объявляет — UActorDescContainerInstance::FInitializeParams InitParams(InParams.ContainerPackageName, bCreateContainerInstanceHierarchy);
2265   Записывает в InitParams.ContentBundleGuid значение InParams.ContentBundleGuid
2266   Записывает в InitParams.ExternalDataLayerAsset значение InParams.ExternalDataLayerAsset
2267   Записывает в InitParams.bShouldRegisterEditorDeletages значение InParams.bShouldRegisterEditorDeletages
2268   Записывает в InitParams.bShouldGatherInternalActors значение InParams.bShouldGatherInternalActors
2270   Объявляет — const FWorldDataLayersActorDesc* WorldDataLayerActorsDesc = nullptr;
2271   Записывает в InitParams.FilterActorDescFunc значение [this, &WorldDataLayerActorsDesc, &InParams](const FWorldPartitionActorDesc* ActorDesc) { if (InParams.FilterActorDescFunc && !InParams.FilterActorDescFunc(ActorDesc)) { return false; } // Filter duplicate WorldDataLayers if (ActorDesc->GetActorNativeClass()->IsChildOf<AWorldDataLayers>()) { const FWorldDataLayersActorDesc* FoundWorldDataLayerActorsDesc = StaticCast<const FWorldDataLayersActorDesc*>(ActorDesc); if (FoundWorldDataLayerActorsDesc != nullptr && WorldDataLayerActorsDesc != nullptr) { UE_LOGF(LogWorldPartition, Warning, "Found WorldDataLayers actor '%ls' (%ls), but another WorldDataLayers actor '%ls' (%ls) already exists. Actor will be ignored, clean up the invalid actor to remove the warning.", *ActorDesc->GetActorLabelOrName().ToString(), *ActorDesc->GetActorPackage().ToString(), *WorldDataLayerActorsDesc->GetActorLabelOrName().ToString(), *WorldDataLayerActorsDesc->GetActorPackage().ToString()); return false; } WorldDataLayerActorsDesc = FoundWorldDataLayerActorsDesc; } // Filter actors with duplicated GUID in WorldPartition (across containers): // difference with the duplicate check in UActorDescContainerInstance is that WorldPartition is a collection of containers so same Guid could exist across those containers // which wouldn't be validated by the container itself.
			if (GetActorDescInstance(ActorDesc->GetGuid()))
			{
				UE_LOGF(LogWorldPartition, Warning, "Found existing actor descriptor guid `%ls`: Actor: '%ls' from package '%ls'", *ActorDesc->GetGuid().ToString(), *ActorDesc->GetActorNameString(), *ActorDesc->GetActorPackage().ToString()); return false; } return true; }
2310   Записывает в InitParams.OnInitializedFunc значение [&InParams](UActorDescContainerInstance* InActorDescContainerInstance) { if (InParams.OnInitializedFunc) { InParams.OnInitializedFunc(InActorDescContainerInstance); } }
2318   Объявляет — UClass* ContainerInstanceClassPtr = ContainerInstanceClass.Get() ? ContainerInstanceClass.Get() : UActorDescContainerInstance::StaticClass();
2319   Объявляет — UActorDescContainerInstance* ContainerInstanceToRegister = NewObject<UActorDescContainerInstance>(this, ContainerInstanceClassPtr, NAME_None, RF_Transient);
2321   Вызывает OnActorDescContainerInstancePreInitialize.ExecuteIfBound(InitParams, ContainerInstanceToRegister)
2323   Вызывает ContainerInstanceToRegister->Initialize(InitParams)
2325   Вызывает AddContainer(ContainerInstanceToRegister)
2327   Если (ActorDescContainerInstance && EditorHash)
2329     Вызывает check(ActorDescContainerInstance->IsInitialized())
2331     Вызывает InitializeActorDescContainerEditorStreaming(ContainerInstanceToRegister)
2334   Вызывает OnActorDescContainerInstanceRegistered.Broadcast(ContainerInstanceToRegister)
2336   Возвращает ContainerInstanceToRegister
2339 Возвращает nullptr
```

<a id="sym-1362964"></a>

## UWorldPartition::RegisterActorDescContainerInstance::__anona0e558cb1002

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2272 · function

```
UWorldPartition::RegisterActorDescContainerInstance::__anona0e558cb1002(const FWorldPartitionActorDesc* ActorDesc)
```

Лямбда AST · строки 2272–2308

```
2271 Захват лямбды — [this, &WorldDataLayerActorsDesc, &InParams]
2273 Если (InParams.FilterActorDescFunc && !InParams.FilterActorDescFunc(ActorDesc))
2275   Возвращает false
2279 Если (ActorDesc->GetActorNativeClass()->IsChildOf<AWorldDataLayers>())
2281   Объявляет — const FWorldDataLayersActorDesc* FoundWorldDataLayerActorsDesc = StaticCast<const FWorldDataLayersActorDesc*>(ActorDesc);
2282   Если (FoundWorldDataLayerActorsDesc != nullptr && WorldDataLayerActorsDesc != nullptr)
2284     Вызывает UE_LOGF(LogWorldPartition, Warning, "Found WorldDataLayers actor '%ls' (%ls), but another WorldDataLayers actor '%ls' (%ls) already exists. Actor will be ignored, clean up the invalid actor to remove the warning.", *ActorDesc->GetActorLabelOrName().ToString(), *ActorDesc->GetActorPackage().ToString(), *WorldDataLayerActorsDesc->GetActorLabelOrName().ToString(), *WorldDataLayerActorsDesc->GetActorPackage().ToString())
2289     Возвращает false
2292   Записывает в WorldDataLayerActorsDesc значение FoundWorldDataLayerActorsDesc
2298 Если (GetActorDescInstance(ActorDesc->GetGuid()))
2300   Вызывает UE_LOGF(LogWorldPartition, Warning, "Found existing actor descriptor guid `%ls`: Actor: '%ls' from package '%ls'", *ActorDesc->GetGuid().ToString(), *ActorDesc->GetActorNameString(), *ActorDesc->GetActorPackage().ToString())
2304   Возвращает false
2307 Возвращает true
```

<a id="sym-1362965"></a>

## UWorldPartition::RegisterActorDescContainerInstance::__anona0e558cb1102

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2311 · function

```
UWorldPartition::RegisterActorDescContainerInstance::__anona0e558cb1102(UActorDescContainerInstance* InActorDescContainerInstance)
```

Лямбда AST · строки 2311–2316

```
2310 Захват лямбды — [&InParams]
2312 Если (InParams.OnInitializedFunc)
2314   Вызывает InParams.OnInitializedFunc(InActorDescContainerInstance)
```

<a id="sym-1362966"></a>

## UWorldPartition::UnregisterActorDescContainerInstance

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2342 · function

```
bool UWorldPartition::UnregisterActorDescContainerInstance(UActorDescContainerInstance * InActorDescContainerInstance)
```

AST · строки 2342–2382

```
2344 Если (Contains(InActorDescContainerInstance->GetContainerPackage()))
2346   Объявляет — TArray<FGuid> ActorGuids;
2347   Цикл — for (UActorDescContainerInstance::TIterator<> It(InActorDescContainerInstance); It; ++It)
2349     Объявляет — FWorldPartitionHandle ActorHandle(this, It->GetGuid());
2350     Если (ActorHandle.IsValid())
2352       Вызывает ActorGuids.Add(It->GetGuid())
2356   Вызывает UnpinActors(ActorGuids)
2358   Если (ForceLoadedActors)
2360     Вызывает ForceLoadedActors->RemoveActors(ActorGuids)
2363   Вызывает OnActorDescContainerInstanceUnregistered.Broadcast(InActorDescContainerInstance)
2366   Если (ShouldHashUnhashActorDescInstances() && (IsInitialized() || InActorDescContainerInstance->IsInitialized()))
2368     Цикл — for (UActorDescContainerInstance::TIterator<> It(InActorDescContainerInstance); It; ++It)
2370       Вызывает UnhashActorDescInstance(*It)
2374   Вызывает InActorDescContainerInstance->Uninitialize()
2376   Вызывает verify(RemoveContainer(InActorDescContainerInstance))
2378   Возвращает true
2381 Возвращает false
```

<a id="sym-1362967"></a>

## UWorldPartition::UninitializeActorDescContainers

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2384 · function

```
void UWorldPartition::UninitializeActorDescContainers()
```

AST · строки 2384–2392

```
2386 Перебор — for (UActorDescContainerInstance* ContainerInstance : ActorDescContainerInstanceCollection)
2388   Вызывает ContainerInstance->Uninitialize()
2391 Вызывает Empty()
```

<a id="sym-1362968"></a>

## UWorldPartition::PinActors

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2394 · function

```
void UWorldPartition::PinActors(const TArray<FGuid> & ActorGuids)
```

AST · строки 2394–2400

```
2396 Если (PinnedActors)
2398   Вызывает PinnedActors->AddActors(ActorGuids)
```

<a id="sym-1362969"></a>

## UWorldPartition::UnpinActors

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2402 · function

```
void UWorldPartition::UnpinActors(const TArray<FGuid> & ActorGuids)
```

AST · строки 2402–2408

```
2404 Если (PinnedActors)
2406   Вызывает PinnedActors->RemoveActors(ActorGuids)
```

<a id="sym-1362970"></a>

## UWorldPartition::IsActorPinned

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2410 · function

```
bool UWorldPartition::IsActorPinned(const FGuid & ActorGuid) const
```

AST · строки 2410–2417

```
2412 Если (PinnedActors)
2414   Возвращает PinnedActors->ContainsActor(ActorGuid)
2416 Возвращает false
```

<a id="sym-1362971"></a>

## UWorldPartition::LoadLastLoadedRegions

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2419 · function

```
void UWorldPartition::LoadLastLoadedRegions(const TArray<FBox> & EditorLastLoadedRegions)
```

AST · строки 2419–2432

```
2421 Перебор — for (const FBox& EditorLastLoadedRegion : EditorLastLoadedRegions)
2423   Если (EditorLastLoadedRegion.IsValid)
2425     Объявляет — UWorldPartitionEditorLoaderAdapter* EditorLoaderAdapter = CreateEditorLoaderAdapter<FLoaderAdapterShape>(World, EditorLastLoadedRegion, TEXT("Last Loaded Region"));
2426     Объявляет — IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = EditorLoaderAdapter->GetLoaderAdapter();
2427     Вызывает check(LoaderAdapter)
2428     Вызывает LoaderAdapter->SetUserCreated(true)
2429     Вызывает LoaderAdapter->Load()
```

<a id="sym-1362972"></a>

## UWorldPartition::LoadLastLoadedRegions

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2434 · function

```
void UWorldPartition::LoadLastLoadedRegions()
```

AST · строки 2434–2449

```
2436 Вызывает check(IsMainWorldPartition())
2438 Объявляет — TArray<FBox> EditorLastLoadedRegions = GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->GetEditorLoadedRegions(World);
2439 Вызывает LoadLastLoadedRegions(EditorLastLoadedRegions)
2441 Объявляет — TArray<FName> EditorLoadedLocationVolumes = GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->GetEditorLoadedLocationVolumes(World);
2442 Перебор — for (const FName& EditorLoadedLocationVolume : EditorLoadedLocationVolumes)
2444   Если (ALocationVolume* LocationVolume = FindObject<ALocationVolume>(World->PersistentLevel, *EditorLoadedLocationVolume.ToString()))
2446     Записывает в LocationVolume->bIsAutoLoad значение true
```

<a id="sym-1362973"></a>

## UWorldPartition::OnLoaderAdapterStateChanged

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2451 · function

```
void UWorldPartition::OnLoaderAdapterStateChanged(IWorldPartitionActorLoaderInterface::ILoaderAdapter * InLoaderAdapter)
```

AST · строки 2451–2459

```
2453 Если (InLoaderAdapter->GetUserCreated())
2455   Обновляет NumUserCreatedLoadedRegions операцией += с InLoaderAdapter->IsLoaded() ? 1 : -1
2458 Вызывает LoaderAdapterStateChanged.Broadcast(InLoaderAdapter)
```

<a id="sym-1362974"></a>

## UWorldPartition::IsStandaloneHLODAllowed

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2461 · function

```
bool UWorldPartition::IsStandaloneHLODAllowed() const
```

AST · строки 2461–2464

```
2463 Возвращает bEnableStreaming && GetDefault<UEditorExperimentalSettings>()->bEnableStandaloneHLOD
```

<a id="sym-1362975"></a>

## UWorldPartition::OnWorldRenamed

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2466 · function

```
void UWorldPartition::OnWorldRenamed(UWorld * RenamedWorld)
```

AST · строки 2466–2472

```
2468 Если (GetWorld() == RenamedWorld)
2470   Вызывает ActorDescContainerInstance->SetContainerPackage(GetWorld()->GetPackage()->GetFName())
```

<a id="sym-1362976"></a>

## UWorldPartition::RemapSoftObjectPath

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2474 · function

```
void UWorldPartition::RemapSoftObjectPath(FSoftObjectPath & ObjectPath) const
```

AST · строки 2474–2480

```
2476 Если (StreamingPolicy)
2478   Вызывает StreamingPolicy->RemapSoftObjectPath(ObjectPath)
```

<a id="sym-1362977"></a>

## UWorldPartition::ConvertContainerPathToEditorPath

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2482 · function

```
bool UWorldPartition::ConvertContainerPathToEditorPath(const FActorContainerID & InContainerID,const FSoftObjectPath & InPath,FSoftObjectPath & OutPath) const
```

AST · строки 2482–2485

```
2484 Возвращает StreamingPolicy ? StreamingPolicy->ConvertContainerPathToEditorPath(InContainerID, InPath, OutPath) : false
```

<a id="sym-1362978"></a>

## UWorldPartition::GetEditorWorldBounds

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2487 · function

```
FBox UWorldPartition::GetEditorWorldBounds() const
```

AST · строки 2487–2504

```
2489 Если (EditorHash)
2491   Если (IsStreamingEnabled())
2493     Объявляет — const FBox EditorWorldBounds = EditorHash->GetEditorWorldBounds();
2495     Если (EditorWorldBounds.IsValid)
2497       Возвращает EditorWorldBounds
2501   Возвращает EditorHash->GetNonSpatialBounds()
2503 Возвращает FBox()
```

<a id="sym-1362979"></a>

## UWorldPartition::GetRuntimeWorldBounds

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2506 · function

```
FBox UWorldPartition::GetRuntimeWorldBounds() const
```

AST · строки 2506–2523

```
2508 Если (EditorHash)
2510   Если (IsStreamingEnabled())
2512     Объявляет — const FBox RuntimeWorldBounds = EditorHash->GetRuntimeWorldBounds();
2514     Если (RuntimeWorldBounds.IsValid)
2516       Возвращает RuntimeWorldBounds
2520   Возвращает EditorHash->GetNonSpatialBounds()
2522 Возвращает FBox()
```

<a id="sym-1362980"></a>

## UWorldPartition::ShouldStripRuntimeCellByTransformerStack

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2525 · function

```
bool UWorldPartition::ShouldStripRuntimeCellByTransformerStack(const UWorldPartitionRuntimeCell * InCell) const
```

AST · строки 2525–2537

```
2527 Перебор — for (const FRuntimeCellTransformerInstance& TransformerInstance : RuntimeCellsTransformerStack)
2529   Если (TransformerInstance.Class && TransformerInstance.ShouldStripRuntimeCell(InCell))
2531     Вызывает UE_LOGF(LogWorldPartition, Log, "Stripping runtime cell '%ls' by transformer '%ls'", *InCell->GetDebugName(), *TransformerInstance.Class->GetName())
2533     Возвращает true
2536 Возвращает false
```

<a id="sym-1362981"></a>

## UWorldPartition::ApplyRuntimeCellsTransformerStack

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2539 · function

```
void UWorldPartition::ApplyRuntimeCellsTransformerStack(UWorldPartitionRuntimeCell * InCell)
```

AST · строки 2539–2561

```
2541 Если (!RuntimeCellsTransformerStack.IsEmpty())
2543   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApplyRuntimeCellsTransformerStack_RuntimeCell)
2545   Перебор — for (const FRuntimeCellTransformerInstance& TransformerInstance : RuntimeCellsTransformerStack)
2547     Если (TransformerInstance.Class)
2549       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*TransformerInstance.Class->GetName())
2551       Объявляет — TPair<double, int32>& TotalStats = RuntimeCellsTransformerStackTimes.FindOrAdd(TransformerInstance.Class);
2552       Обновляет TotalStats.Key операцией -= с FPlatformTime::Seconds()
2554       Вызывает TransformerInstance.TransformRuntimeCell(InCell)
2556       Обновляет TotalStats.Key операцией += с FPlatformTime::Seconds()
2557       Операция — TotalStats.Value++
```

<a id="sym-1362982"></a>

## UWorldPartition::ApplyRuntimeCellsTransformerStack

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2563 · function

```
void UWorldPartition::ApplyRuntimeCellsTransformerStack(ULevel * InLevel)
```

AST · строки 2563–2680

```
2565 Если (!RuntimeCellsTransformerStack.IsEmpty())
2567   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApplyRuntimeCellsTransformerStack_Level)
2569   Объявляет — auto ApplyTransformPhase = [this, InLevel](TFunction<void(const FRuntimeCellTransformerInstance& TransformerInstance, ULevel* Level)> Func) { for (const FRuntimeCellTransformerInstance& TransformerInstance : RuntimeCellsTransformerStack) { if (TransformerInstance.Class) { TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*TransformerInstance.Class->GetName()); TPair<double, int32>& TotalStats = RuntimeCellsTransformerStackTimes.FindOrAdd(TransformerInstance.Class); TotalStats.Key -= FPlatformTime::Seconds(); Func(TransformerInstance, InLevel); TotalStats.Key += FPlatformTime::Seconds(); TotalStats.Value++; } } };
2589   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RerunConstructionScripts)
2593   Объявляет — TArray<TObjectPtr<AActor>> LevelActors;
2594   Вызывает Algo::CopyIf(InLevel->Actors, LevelActors, [](AActor* InActor) { return IsValid(InActor) && !InActor->IsChildActor(); })
2599   Объявляет — TMap<UObject*, UObject*> CombinedReplacementMap;
2601   Перебор — for (TObjectPtr<AActor>& LevelActor : LevelActors)
2604     Если (IsValid(LevelActor))
2606       Объявляет — FDelegateHandle OnComponentsReplacedHandle = LevelActor->OnComponentsReplaced.AddLambda([&CombinedReplacementMap](const TMap<UObject*, UObject*>& ReplacementMap) { CombinedReplacementMap.Append(ReplacementMap); });
2611       Вызывает LevelActor->RerunConstructionScripts()
2613       Вызывает LevelActor->OnComponentsReplaced.Remove(OnComponentsReplacedHandle)
2617   Объявляет — TMap<UObject*, UObject*> FinalReplacementMap;
2618   Объявляет — TSet<UObject*> CurrentlyResolving;
2619   Объявляет — TFunction<UObject*(UObject*)> ResolveFinalReplacement = [&CombinedReplacementMap, &FinalReplacementMap, &CurrentlyResolving, &ResolveFinalReplacement](UObject* Object) -> UObject* { // Already resolved if (UObject** Final = FinalReplacementMap.Find(Object)) { return *Final; } // Track objects being currently resolved to enable cycle detection bool bIsAlreadyInSet = false; CurrentlyResolving.Add(Object, &bIsAlreadyInSet); // Cycle detection if (bIsAlreadyInSet) { UE_LOGF(LogWorldPartition, Log, "Detected cycle in object remapping during ApplyRuntimeCellsTransformerStack at %ls, ignoring", *GetNameSafe(Object)); return nullptr; } // Resolve final replacement recursively UObject* FinalReplacement = Object; if (UObject** ReplacementObject = CombinedReplacementMap.Find(Object)) { FinalReplacement = ResolveFinalReplacement(*ReplacementObject); } // Finished resolving, remove from currently resolving objects CurrentlyResolving.Remove(Object); // Add to the final map if found replacement if (FinalReplacement != Object) { FinalReplacementMap.Add(Object, FinalReplacement); } return FinalReplacement; };
2658   Перебор — for (TPair<UObject*, UObject*> Replacement : CombinedReplacementMap)
2660     Вызывает ResolveFinalReplacement(Replacement.Key)
2664   Объявляет — FArchiveReplaceObjectRef<UObject> ReplaceAr(InLevel, FinalReplacementMap);
2668   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PreTransform)
2669   Вызывает ApplyTransformPhase([](const FRuntimeCellTransformerInstance& TransformerInstance, ULevel* Level) { TransformerInstance.PreTransform(Level); })
2672   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Transform)
2673   Вызывает ApplyTransformPhase([](const FRuntimeCellTransformerInstance& TransformerInstance, ULevel* Level) { TransformerInstance.Transform(Level); })
2676   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PostTransform)
2677   Вызывает ApplyTransformPhase([](const FRuntimeCellTransformerInstance& TransformerInstance, ULevel* Level) { TransformerInstance.PostTransform(Level); })
```

<a id="sym-1362983"></a>

## UWorldPartition::ApplyRuntimeCellsTransformerStack::__anona0e558cb1202

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2570 · function

```
UWorldPartition::ApplyRuntimeCellsTransformerStack::__anona0e558cb1202(TFunction<void(const FRuntimeCellTransformerInstance& TransformerInstance, ULevel* Level)> Func)
```

Лямбда AST · строки 2570–2586

```
2569 Захват лямбды — [this, InLevel]
2571 Перебор — for (const FRuntimeCellTransformerInstance& TransformerInstance : RuntimeCellsTransformerStack)
2573   Если (TransformerInstance.Class)
2575     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*TransformerInstance.Class->GetName())
2577     Объявляет — TPair<double, int32>& TotalStats = RuntimeCellsTransformerStackTimes.FindOrAdd(TransformerInstance.Class);
2578     Обновляет TotalStats.Key операцией -= с FPlatformTime::Seconds()
2580     Вызывает Func(TransformerInstance, InLevel)
2582     Обновляет TotalStats.Key операцией += с FPlatformTime::Seconds()
2583     Операция — TotalStats.Value++
```

<a id="sym-1362984"></a>

## UWorldPartition::ApplyRuntimeCellsTransformerStack::__anona0e558cb1302

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2595 · function

```
UWorldPartition::ApplyRuntimeCellsTransformerStack::__anona0e558cb1302(AActor* InActor)
```

Лямбда AST · строки 2595–2597

```
2594 Захват лямбды — []
2596 Возвращает IsValid(InActor) && !InActor->IsChildActor()
```

<a id="sym-1362985"></a>

## UWorldPartition::ApplyRuntimeCellsTransformerStack::__anona0e558cb1402

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2607 · function

```
UWorldPartition::ApplyRuntimeCellsTransformerStack::__anona0e558cb1402(const TMap<UObject*, UObject*>& ReplacementMap)
```

Лямбда AST · строки 2607–2609

```
2606 Захват лямбды — [&CombinedReplacementMap]
2608 Вызывает CombinedReplacementMap.Append(ReplacementMap)
```

<a id="sym-1362986"></a>

## UWorldPartition::ApplyRuntimeCellsTransformerStack::__anona0e558cb1502

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2620 · function

```
UObject * UWorldPartition::ApplyRuntimeCellsTransformerStack::__anona0e558cb1502(UObject* Object)
```

Лямбда AST · строки 2620–2655

```
2619 Захват лямбды — [&CombinedReplacementMap, &FinalReplacementMap, &CurrentlyResolving, &ResolveFinalReplacement]
2622 Если (UObject** Final = FinalReplacementMap.Find(Object))
2624   Возвращает *Final
2628 Объявляет — bool bIsAlreadyInSet = false;
2629 Вызывает CurrentlyResolving.Add(Object, &bIsAlreadyInSet)
2632 Если (bIsAlreadyInSet)
2634   Вызывает UE_LOGF(LogWorldPartition, Log, "Detected cycle in object remapping during ApplyRuntimeCellsTransformerStack at %ls, ignoring", *GetNameSafe(Object))
2635   Возвращает nullptr
2639 Объявляет — UObject* FinalReplacement = Object;
2640 Если (UObject** ReplacementObject = CombinedReplacementMap.Find(Object))
2642   Записывает в FinalReplacement значение ResolveFinalReplacement(*ReplacementObject)
2646 Вызывает CurrentlyResolving.Remove(Object)
2649 Если (FinalReplacement != Object)
2651   Вызывает FinalReplacementMap.Add(Object, FinalReplacement)
2654 Возвращает FinalReplacement
```

<a id="sym-1362987"></a>

## UWorldPartition::ApplyRuntimeCellsTransformerStack::__anona0e558cb1602

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2669 · function

```
UWorldPartition::ApplyRuntimeCellsTransformerStack::__anona0e558cb1602(const FRuntimeCellTransformerInstance& TransformerInstance, ULevel* Level)
```

Лямбда AST · строки 2669–2669

```
2669 Захват лямбды — []
2669 Вызывает TransformerInstance.PreTransform(Level)
```

<a id="sym-1362988"></a>

## UWorldPartition::ApplyRuntimeCellsTransformerStack::__anona0e558cb1702

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2673 · function

```
UWorldPartition::ApplyRuntimeCellsTransformerStack::__anona0e558cb1702(const FRuntimeCellTransformerInstance& TransformerInstance, ULevel* Level)
```

Лямбда AST · строки 2673–2673

```
2673 Захват лямбды — []
2673 Вызывает TransformerInstance.Transform(Level)
```

<a id="sym-1362989"></a>

## UWorldPartition::ApplyRuntimeCellsTransformerStack::__anona0e558cb1802

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2677 · function

```
UWorldPartition::ApplyRuntimeCellsTransformerStack::__anona0e558cb1802(const FRuntimeCellTransformerInstance& TransformerInstance, ULevel* Level)
```

Лямбда AST · строки 2677–2677

```
2677 Захват лямбды — []
2677 Вызывает TransformerInstance.PostTransform(Level)
```

<a id="sym-1362990"></a>

## UWorldPartition::HasRuntimeCellTransformerOfType

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2682 · function

```
bool UWorldPartition::HasRuntimeCellTransformerOfType(const UClass * InCellTransformerClass)
```

AST · строки 2682–2692

```
2684 Перебор — for (const FRuntimeCellTransformerInstance& TransformerInstance : RuntimeCellsTransformerStack)
2686   Если (TransformerInstance.Class.Get() == InCellTransformerClass)
2688     Возвращает true
2691 Возвращает false
```

<a id="sym-1362991"></a>

## UWorldPartition::AddRuntimeCellTransformerOfType

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2694 · function

```
void UWorldPartition::AddRuntimeCellTransformerOfType(TSubclassOf<UWorldPartitionRuntimeCellTransformer> InCellTransformerClass,int32 PositionToInsert)
```

AST · строки 2694–2718

```
2696 Объявляет — UClass* CellTransformerClass = InCellTransformerClass;
2697 Если (ensure(CellTransformerClass != nullptr))
2699   Объявляет — int32 Index;
2700   Если (PositionToInsert >= 0)
2702     Записывает в Index значение PositionToInsert
2704   Иначе
2707     Записывает в Index значение RuntimeCellsTransformerStack.Num() + 1 + PositionToInsert
2710   Если (ensure((Index >= 0) && (Index <= RuntimeCellsTransformerStack.Num())))
2712     Вызывает RuntimeCellsTransformerStack.InsertDefaulted(Index)
2713     Объявляет — FRuntimeCellTransformerInstance& TransformerInstance = RuntimeCellsTransformerStack[Index];
2714     Записывает в TransformerInstance.Class значение CellTransformerClass
2715     Записывает в TransformerInstance.Instance значение TransformerInstance.Class ? NewObject<UWorldPartitionRuntimeCellTransformer>(this, TransformerInstance.Class, NAME_None, RF_Transactional) : nullptr
```

<a id="sym-1362992"></a>

## UWorldPartition::SupportsWorldAssetStreaming

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2722 · function

```
bool UWorldPartition::SupportsWorldAssetStreaming(const FName & InTargetGrid)
```

AST · строки 2722–2725

```
2724 Возвращает RuntimeHash ? RuntimeHash->SupportsWorldAssetStreaming(InTargetGrid) : false
```

<a id="sym-1362993"></a>

## UWorldPartition::RegisterWorldAssetStreaming

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2727 · function

```
FGuid UWorldPartition::RegisterWorldAssetStreaming(const FRegisterWorldAssetStreamingParams & InParams)
```

AST · строки 2727–2731

```
2729 Вызывает OnPreChangeStreamingContent()
2730 Возвращает RuntimeHash ? RuntimeHash->RegisterWorldAssetStreaming(InParams) : FGuid()
```

<a id="sym-1362994"></a>

## UWorldPartition::UnregisterWorldAssetStreaming

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2733 · function

```
bool UWorldPartition::UnregisterWorldAssetStreaming(const FGuid & InWorldAssetStreamingGuid)
```

AST · строки 2733–2737

```
2735 Вызывает OnPreChangeStreamingContent()
2736 Возвращает RuntimeHash ? RuntimeHash->UnregisterWorldAssetStreaming(InWorldAssetStreamingGuid) : false
```

<a id="sym-1362995"></a>

## UWorldPartition::GetWorldAssetStreamingCells

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2739 · function

```
TArray<UWorldPartitionRuntimeCell * > UWorldPartition::GetWorldAssetStreamingCells(const FGuid & InWorldAssetStreamingGuid)
```

AST · строки 2739–2742

```
2741 Возвращает RuntimeHash ? RuntimeHash->GetWorldAssetStreamingCells(InWorldAssetStreamingGuid) : TArray<UWorldPartitionRuntimeCell*>()
```

<a id="sym-1362996"></a>

## UWorldPartition::AddReferencedObject

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2744 · function

```
void UWorldPartition::AddReferencedObject(UObject * InObject)
```

Передаёт управление ReferencedObjects.Add с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 2744–2747

```
2746 Вызывает ReferencedObjects.Add(InObject)
```

<a id="sym-1362997"></a>

## UWorldPartition::RemoveReferencedObject

Source/Runtime/Engine/Private/WorldPartition/WorldPartition.cpp, строка 2749 · function

```
void UWorldPartition::RemoveReferencedObject(UObject * InObject)
```

Передаёт управление ReferencedObjects.Remove с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 2749–2752

```
2751 Вызывает ReferencedObjects.Remove(InObject)
```

<a id="sym-1362998"></a>

## GetDefaultActorDescGuid

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionActorDesc.cpp, строка 41 · function

```
FGuid GetDefaultActorDescGuid(const FWorldPartitionActorDesc * ActorDesc)
```

AST · строки 41–47

```
43 Объявляет — FArchiveMD5 ArMD5;
44 Объявляет — FString ClassPath = ActorDesc->GetBaseClass().IsValid() ? ActorDesc->GetBaseClass().ToString() : ActorDesc->GetNativeClass().ToString();
45 Операция — ArMD5 << ClassPath
46 Возвращает ArMD5.GetGuidFromHash()
```

<a id="sym-1362999"></a>

## FWorldPartitionComponentDesc::FWorldPartitionComponentDesc

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionActorDesc.cpp, строка 49 · function

```
FWorldPartitionComponentDesc::FWorldPartitionComponentDesc()
```

AST · строки 49–50

```
50 Пустое тело функции.
```

<a id="sym-1363000"></a>

## FWorldPartitionComponentDesc::Init

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionActorDesc.cpp, строка 52 · function

```
void FWorldPartitionComponentDesc::Init(const UActorComponent * InComponent)
```

AST · строки 52–71

```
54 Вызывает check(IsValid(InComponent))
56 Объявляет — UClass* ComponentClass = InComponent->GetClass();
59 Записывает в ComponentNativeClass значение GetParentNativeClass(ComponentClass)
60 Записывает в NativeClass значение *ComponentNativeClass->GetPathName()
63 Если (!ComponentClass->IsNative())
65   Записывает в BaseClass значение *ComponentClass->GetPathName()
68 Объявляет — FString CleanComponentName = InComponent->GetName();
69 Вызывает CleanComponentName.RemoveFromEnd(UActorComponent::ComponentTemplateNameSuffix)
70 Записывает в ComponentName значение *CleanComponentName
```

